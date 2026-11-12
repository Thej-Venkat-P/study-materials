//! `line_server`: a small concurrent TCP server speaking a one-line-per-command protocol.
//!
//! ```text
//! PING            -> PONG
//! SET key value   -> OK
//! GET key         -> VALUE <value>   or   NIL
//! DEL key         -> 1 or 0
//! INCR key        -> the new integer value (a missing key counts as 0)
//! COUNT           -> number of keys
//! CONNS           -> number of connections accepted so far
//! QUIT            -> BYE, then the server closes the connection
//! anything else   -> ERR <reason>
//! ```
//!
//! The protocol logic ([`handle_line`]) is an ordinary synchronous function. The
//! async part ([`serve`], [`handle_connection`]) only moves lines between sockets
//! and that function. Only `127.0.0.1` is ever used by the tests and the binary.

use std::collections::HashMap;
use std::future::Future;
use std::io;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinSet;

/// The longest line (in bytes, newline included) a client may send.
pub const MAX_LINE: usize = 1024;

/// State shared by every connection.
#[derive(Debug, Default)]
pub struct Db {
    map: Mutex<HashMap<String, String>>,
    connections: AtomicUsize,
}

impl Db {
    /// An empty database.
    pub fn new() -> Db {
        Db::default()
    }

    /// Locks the map. The lock is only ever held for a few lines of synchronous code,
    /// never across an `.await`. A poisoned lock is still usable: the map itself is
    /// always left consistent by the operations below.
    fn map(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.map.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// What to send back, and whether to hang up afterwards.
#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    /// Send this line and keep the connection open.
    Line(String),
    /// Send this line, then close the connection.
    Close(String),
}

/// Executes one protocol line against `db`. Pure logic: no sockets, no `.await`.
pub fn handle_line(db: &Db, line: &str) -> Reply {
    let line = line.trim_end_matches(['\r', '\n']);
    let mut parts = line.splitn(3, ' ');
    let cmd = parts.next().unwrap_or("").to_ascii_uppercase();
    let (a, b) = (parts.next(), parts.next());
    let text = match (cmd.as_str(), a, b) {
        ("PING", None, None) => "PONG".to_string(),
        ("SET", Some(k), Some(v)) => {
            db.map().insert(k.to_string(), v.to_string());
            "OK".to_string()
        }
        ("GET", Some(k), None) => match db.map().get(k) {
            Some(v) => format!("VALUE {v}"),
            None => "NIL".to_string(),
        },
        ("DEL", Some(k), None) => if db.map().remove(k).is_some() {
            "1"
        } else {
            "0"
        }
        .to_string(),
        ("INCR", Some(k), None) => {
            let mut map = db.map();
            let current = map.get(k).map_or(Ok(0), |v| v.parse::<i64>());
            match current {
                Ok(n) => {
                    let next = n + 1;
                    map.insert(k.to_string(), next.to_string());
                    next.to_string()
                }
                Err(_) => "ERR value is not an integer".to_string(),
            }
        }
        ("COUNT", None, None) => db.map().len().to_string(),
        ("CONNS", None, None) => db.connections.load(Ordering::Relaxed).to_string(),
        ("QUIT", None, None) => return Reply::Close("BYE".to_string()),
        ("", None, None) => "ERR empty command".to_string(),
        ("PING" | "SET" | "GET" | "DEL" | "INCR" | "COUNT" | "CONNS" | "QUIT", ..) => {
            "ERR wrong number of arguments".to_string()
        }
        _ => "ERR unknown command".to_string(),
    };
    Reply::Line(text)
}

/// Serves one client until it quits, disconnects, sends a too-long line, or `shutdown`
/// changes. Returns `Ok(())` for all of those; only real I/O errors are `Err`.
pub async fn handle_connection(
    stream: TcpStream,
    db: Arc<Db>,
    mut shutdown: watch::Receiver<bool>,
) -> io::Result<()> {
    db.connections.fetch_add(1, Ordering::Relaxed);
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    loop {
        line.clear();
        // `take` caps how much one line may read, so a client cannot make us buffer forever.
        let mut limited = (&mut reader).take(MAX_LINE as u64 + 1);
        let n = tokio::select! {
            n = limited.read_line(&mut line) => n?,
            _ = shutdown.changed() => return Ok(()),
        };
        if n == 0 {
            return Ok(()); // the client closed its side
        }
        if line.len() > MAX_LINE {
            write_half.write_all(b"ERR line too long\n").await?;
            return Ok(());
        }
        let reply = handle_line(&db, &line);
        let (text, close) = match reply {
            Reply::Line(t) => (t, false),
            Reply::Close(t) => (t, true),
        };
        write_half.write_all(format!("{text}\n").as_bytes()).await?;
        if close {
            return Ok(());
        }
    }
}

/// Accepts connections on `listener` and serves each one in its own task until the
/// `shutdown` future completes. Then it tells every connection to stop and waits for
/// them, so `serve` returns only when everything has finished.
pub async fn serve(
    listener: TcpListener,
    db: Arc<Db>,
    shutdown: impl Future<Output = ()>,
) -> io::Result<()> {
    let (stop_tx, stop_rx) = watch::channel(false);
    let mut tasks = JoinSet::new();
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (stream, _addr) = accepted?;
                tasks.spawn(handle_connection(stream, Arc::clone(&db), stop_rx.clone()));
            }
            _ = &mut shutdown => break,
        }
    }
    let _ = stop_tx.send(true);
    while tasks.join_next().await.is_some() {}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(db: &Db, input: &str) -> String {
        match handle_line(db, input) {
            Reply::Line(t) | Reply::Close(t) => t,
        }
    }

    #[test]
    fn ping_set_get_del() {
        let db = Db::new();
        assert_eq!(line(&db, "PING\n"), "PONG");
        assert_eq!(line(&db, "SET name Ada Lovelace\r\n"), "OK");
        assert_eq!(line(&db, "GET name"), "VALUE Ada Lovelace");
        assert_eq!(line(&db, "GET other"), "NIL");
        assert_eq!(line(&db, "DEL name"), "1");
        assert_eq!(line(&db, "DEL name"), "0");
    }

    #[test]
    fn commands_are_case_insensitive_keys_are_not() {
        let db = Db::new();
        line(&db, "set K v");
        assert_eq!(line(&db, "get K"), "VALUE v");
        assert_eq!(line(&db, "get k"), "NIL");
    }

    #[test]
    fn incr_counts_and_rejects_text() {
        let db = Db::new();
        assert_eq!(line(&db, "INCR hits"), "1");
        assert_eq!(line(&db, "INCR hits"), "2");
        line(&db, "SET word hello");
        assert_eq!(line(&db, "INCR word"), "ERR value is not an integer");
        assert_eq!(line(&db, "COUNT"), "2");
    }

    #[test]
    fn errors_for_bad_input() {
        let db = Db::new();
        assert_eq!(line(&db, ""), "ERR empty command");
        assert_eq!(line(&db, "FLY away"), "ERR unknown command");
        assert_eq!(line(&db, "GET"), "ERR wrong number of arguments");
        assert_eq!(line(&db, "SET onlykey"), "ERR wrong number of arguments");
    }

    #[test]
    fn quit_closes() {
        assert_eq!(handle_line(&Db::new(), "QUIT"), Reply::Close("BYE".into()));
    }
}
