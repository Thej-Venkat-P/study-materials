//! `line_server [--port N]`: runs the server on 127.0.0.1 until Ctrl-C.

use std::process::ExitCode;
use std::sync::Arc;

use line_server::{Db, serve};
use tokio::net::TcpListener;

fn parse_port() -> Result<u16, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => Ok(7878),
        [flag, port] if flag == "--port" => port
            .parse::<u16>()
            .map_err(|_| format!("not a valid port: {port}")),
        _ => Err("usage: line_server [--port N]".to_string()),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let port = match parse_port() {
        Ok(p) => p,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::from(2);
        }
    };
    // Bind to the loopback address only: the server is never reachable from other machines.
    let listener = match TcpListener::bind(("127.0.0.1", port)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: cannot bind 127.0.0.1:{port}: {e}");
            return ExitCode::from(2);
        }
    };
    match listener.local_addr() {
        Ok(addr) => println!("listening on {addr}"),
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    }
    let shutdown = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    match serve(listener, Arc::new(Db::new()), shutdown).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
