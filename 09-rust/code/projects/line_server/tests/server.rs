//! Integration tests: a real server on 127.0.0.1 with an OS-chosen port (port 0).

use std::io::{BufRead, BufReader, Write};
use std::net::SocketAddr;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use line_server::{Db, serve};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader as AsyncBufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::time::timeout;

const LIMIT: Duration = Duration::from_secs(5);

/// Starts a server on port 0; returns its address, a shutdown trigger and its task.
async fn start() -> (
    SocketAddr,
    oneshot::Sender<()>,
    tokio::task::JoinHandle<std::io::Result<()>>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = oneshot::channel::<()>();
    let handle = tokio::spawn(serve(listener, Arc::new(Db::new()), async {
        let _ = rx.await;
    }));
    (addr, tx, handle)
}

/// Sends one line and returns the one-line reply.
async fn ask(
    reader: &mut AsyncBufReader<tokio::net::tcp::OwnedReadHalf>,
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    cmd: &str,
) -> String {
    writer
        .write_all(format!("{cmd}\n").as_bytes())
        .await
        .unwrap();
    let mut reply = String::new();
    timeout(LIMIT, reader.read_line(&mut reply))
        .await
        .unwrap()
        .unwrap();
    reply.trim_end().to_string()
}

async fn connect(
    addr: SocketAddr,
) -> (
    AsyncBufReader<tokio::net::tcp::OwnedReadHalf>,
    tokio::net::tcp::OwnedWriteHalf,
) {
    let (r, w) = TcpStream::connect(addr).await.unwrap().into_split();
    (AsyncBufReader::new(r), w)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_client_set_get_quit() {
    let (addr, stop, server) = start().await;
    let (mut r, mut w) = connect(addr).await;
    assert_eq!(ask(&mut r, &mut w, "PING").await, "PONG");
    assert_eq!(ask(&mut r, &mut w, "SET city Chennai").await, "OK");
    assert_eq!(ask(&mut r, &mut w, "GET city").await, "VALUE Chennai");
    assert_eq!(ask(&mut r, &mut w, "QUIT").await, "BYE");
    let mut rest = String::new();
    assert_eq!(
        r.read_line(&mut rest).await.unwrap(),
        0,
        "server closed the connection"
    );
    stop.send(()).unwrap();
    timeout(LIMIT, server).await.unwrap().unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn state_is_shared_between_connections() {
    let (addr, stop, server) = start().await;
    let (mut r1, mut w1) = connect(addr).await;
    let (mut r2, mut w2) = connect(addr).await;
    ask(&mut r1, &mut w1, "SET shared yes").await;
    assert_eq!(ask(&mut r2, &mut w2, "GET shared").await, "VALUE yes");
    assert_eq!(ask(&mut r2, &mut w2, "CONNS").await, "2");
    stop.send(()).unwrap();
    timeout(LIMIT, server).await.unwrap().unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn many_clients_increment_one_counter_without_losing_updates() {
    let (addr, stop, server) = start().await;
    let mut clients = Vec::new();
    for _ in 0..20 {
        clients.push(tokio::spawn(async move {
            let (mut r, mut w) = connect(addr).await;
            for _ in 0..10 {
                ask(&mut r, &mut w, "INCR hits").await;
            }
        }));
    }
    for c in clients {
        timeout(LIMIT, c).await.unwrap().unwrap();
    }
    let (mut r, mut w) = connect(addr).await;
    assert_eq!(ask(&mut r, &mut w, "GET hits").await, "VALUE 200");
    stop.send(()).unwrap();
    timeout(LIMIT, server).await.unwrap().unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn overlong_line_is_refused_and_connection_closed() {
    let (addr, stop, server) = start().await;
    let (mut r, mut w) = connect(addr).await;
    let long = "x".repeat(line_server::MAX_LINE + 50);
    w.write_all(format!("SET k {long}\n").as_bytes())
        .await
        .unwrap();
    let mut reply = String::new();
    timeout(LIMIT, r.read_line(&mut reply))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reply.trim_end(), "ERR line too long");
    let mut rest = Vec::new();
    timeout(LIMIT, r.read_to_end(&mut rest))
        .await
        .unwrap()
        .unwrap();
    stop.send(()).unwrap();
    timeout(LIMIT, server).await.unwrap().unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn shutdown_ends_serve_even_with_an_idle_client_connected() {
    let (addr, stop, server) = start().await;
    let (mut r, mut w) = connect(addr).await;
    assert_eq!(ask(&mut r, &mut w, "PING").await, "PONG");
    stop.send(()).unwrap();
    timeout(LIMIT, server)
        .await
        .expect("serve must return")
        .unwrap()
        .unwrap();
    let mut rest = String::new();
    assert_eq!(r.read_line(&mut rest).await.unwrap(), 0);
}

#[test]
fn the_binary_listens_on_loopback_and_answers() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_line_server"))
        .args(["--port", "0"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut first = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut first)
        .unwrap();
    let addr = first.trim().strip_prefix("listening on ").expect("banner");
    assert!(
        addr.starts_with("127.0.0.1:"),
        "bound to loopback only: {addr}"
    );
    let mut stream = std::net::TcpStream::connect(addr).unwrap();
    stream.set_read_timeout(Some(LIMIT)).unwrap();
    stream.write_all(b"PING\n").unwrap();
    let mut reply = String::new();
    BufReader::new(&stream).read_line(&mut reply).unwrap();
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(reply, "PONG\n");
}
