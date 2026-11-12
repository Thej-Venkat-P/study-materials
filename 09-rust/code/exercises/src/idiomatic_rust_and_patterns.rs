//! Lesson i09 — Idiomatic Rust and patterns (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises idiomatic_rust_and_patterns`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::num::ParseIntError;
use std::rc::Rc;

/// A temperature in degrees Celsius (a newtype around `f64`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

/// A temperature in degrees Fahrenheit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fahrenheit(pub f64);

/// Exercise 1: `Fahrenheit = Celsius * 9 / 5 + 32`.
impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        todo!("c.0 * 9.0 / 5.0 + 32.0, wrapped in Fahrenheit")
    }
}

/// A whole percentage from 0 to 100; the private field means only `try_from` can make one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percent(u8);

impl Percent {
    pub fn get(self) -> u8 {
        self.0
    }
}

/// Exercise 2: accept 0..=100, otherwise return an `Err` message.
impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        todo!("a range check, then Ok(Percent(value as u8)) or Err(message)")
    }
}

/// A finished server configuration (what the builder produces).
#[derive(Debug, Clone, PartialEq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

/// Exercise 3: the builder. Defaults: port 80; the host is required.
#[derive(Debug, Default)]
pub struct ServerConfigBuilder {
    host: Option<String>,
    port: Option<u16>,
}

impl ServerConfigBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the host and returns the builder, so calls can be chained.
    #[allow(unused_mut)] // the stub does not use `mut` yet; your solution will
    pub fn host(mut self, host: &str) -> Self {
        todo!("store Some(host) and return self")
    }

    /// Sets the port and returns the builder.
    #[allow(unused_mut)] // the stub does not use `mut` yet; your solution will
    pub fn port(mut self, port: u16) -> Self {
        todo!("store Some(port) and return self")
    }

    /// Err("host is required") if no host was set; Err("port must not be 0") for port 0.
    pub fn build(self) -> Result<ServerConfig, String> {
        todo!("host.ok_or(...)?, port.unwrap_or(80), reject port 0, then Ok a ServerConfig")
    }
}

/// Exercise 4a: look `name` up in `db` (text values), parse the value as a number and add 1.
/// Return `None` if the name is missing or the value is not a number. No `match` needed.
pub fn age_next_year(db: &HashMap<String, String>, name: &str) -> Option<u32> {
    todo!("db.get(name), then and_then with parse().ok(), then map to add 1")
}

/// Exercise 4b: parse every item as `i32` and add them up; the first bad item is the error.
pub fn parse_sum(items: &[&str]) -> Result<i32, ParseIntError> {
    todo!("map each item through parse, then sum into a Result")
}

/// Shared event log used by `Transaction`.
pub type Log = Rc<RefCell<Vec<String>>>;

/// A guard that rolls back unless it is committed (RAII).
pub struct Transaction {
    log: Log,
    committed: bool,
}

impl Transaction {
    /// Provided: starts a transaction and logs `"begin"`.
    pub fn begin(log: &Log) -> Transaction {
        log.borrow_mut().push("begin".to_string());
        Transaction {
            log: Rc::clone(log),
            committed: false,
        }
    }

    /// Exercise 5a: log `"commit"` and make sure the drop will not roll back.
    #[allow(unused_mut)] // the stub does not use `mut` yet; your solution will
    pub fn commit(mut self) {
        todo!("push \"commit\" onto the log and set self.committed to true")
    }
}

/// Exercise 5b: when a transaction is dropped without a commit, log `"rollback"`.
impl Drop for Transaction {
    fn drop(&mut self) {
        // TODO: if !self.committed, push "rollback" onto self.log (keep this body panic-free)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_from_celsius() {
        let f: Fahrenheit = Celsius(100.0).into();
        assert_eq!(f, Fahrenheit(212.0));
        assert_eq!(Fahrenheit::from(Celsius(0.0)), Fahrenheit(32.0));
        assert_eq!(Fahrenheit::from(Celsius(-40.0)), Fahrenheit(-40.0));
    }

    #[test]
    fn ex2_try_from_percent() {
        assert_eq!(Percent::try_from(0).map(Percent::get), Ok(0));
        assert_eq!(Percent::try_from(100).map(Percent::get), Ok(100));
        assert!(Percent::try_from(101).is_err());
        assert!(Percent::try_from(-1).is_err());
        let p: Result<Percent, _> = 55.try_into();
        assert_eq!(p.unwrap().get(), 55);
    }

    #[test]
    fn ex3_builder_ok() {
        let cfg = ServerConfigBuilder::new()
            .host("example.org")
            .port(443)
            .build();
        assert_eq!(
            cfg,
            Ok(ServerConfig {
                host: "example.org".to_string(),
                port: 443
            })
        );
        let default_port = ServerConfigBuilder::new().host("h").build().unwrap();
        assert_eq!(default_port.port, 80);
    }

    #[test]
    fn ex3_builder_errors() {
        assert_eq!(
            ServerConfigBuilder::new().build(),
            Err("host is required".to_string())
        );
        assert_eq!(
            ServerConfigBuilder::new().host("h").port(0).build(),
            Err("port must not be 0".to_string())
        );
    }

    #[test]
    fn ex4_age_next_year() {
        let mut db = HashMap::new();
        db.insert("ada".to_string(), "36".to_string());
        db.insert("bob".to_string(), "n/a".to_string());
        assert_eq!(age_next_year(&db, "ada"), Some(37));
        assert_eq!(age_next_year(&db, "bob"), None);
        assert_eq!(age_next_year(&db, "cy"), None);
    }

    #[test]
    fn ex4_parse_sum() {
        assert_eq!(parse_sum(&["1", "2", "39"]), Ok(42));
        assert_eq!(parse_sum(&[]), Ok(0));
        assert!(parse_sum(&["1", "two", "3"]).is_err());
    }

    #[test]
    fn ex5_commit_does_not_roll_back() {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let tx = Transaction::begin(&log);
        tx.commit();
        assert_eq!(*log.borrow(), vec!["begin", "commit"]);
    }

    #[test]
    fn ex5_drop_rolls_back() {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        {
            let _tx = Transaction::begin(&log);
            // leaving the scope without commit
        }
        assert_eq!(*log.borrow(), vec!["begin", "rollback"]);
    }

    #[test]
    fn ex5_early_return_rolls_back() {
        fn work(log: &Log, fail: bool) -> Result<(), String> {
            let tx = Transaction::begin(log);
            if fail {
                return Err("failed".to_string());
            }
            tx.commit();
            Ok(())
        }
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        assert!(work(&log, true).is_err());
        assert!(work(&log, false).is_ok());
        assert_eq!(*log.borrow(), vec!["begin", "rollback", "begin", "commit"]);
    }
}
