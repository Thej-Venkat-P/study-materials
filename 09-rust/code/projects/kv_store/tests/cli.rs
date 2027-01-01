//! Integration tests: run the `kv_store` binary against a real file.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use kv_store::{KvError, Store};

struct TempLog(PathBuf);

impl TempLog {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("kv_cli_{name}_{}.log", std::process::id()));
        let _ = fs::remove_file(&p);
        TempLog(p)
    }

    fn kv(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_kv_store"))
            .arg(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for TempLog {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn state_persists_between_processes() {
    let t = TempLog::new("persist");
    assert_eq!(t.kv(&["set", "city", "Chennai"]).status.code(), Some(0));
    let o = t.kv(&["get", "city"]);
    assert_eq!(out(&o), "Chennai\n");
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn missing_key_exits_one_and_prints_nothing() {
    let t = TempLog::new("missing");
    let o = t.kv(&["get", "nope"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
}

#[test]
fn delete_then_get() {
    let t = TempLog::new("delete");
    t.kv(&["set", "k", "v"]);
    assert_eq!(t.kv(&["del", "k"]).status.code(), Some(0));
    assert_eq!(t.kv(&["get", "k"]).status.code(), Some(1));
    assert_eq!(t.kv(&["del", "k"]).status.code(), Some(1));
}

#[test]
fn list_is_sorted_and_stats_and_compact_work() {
    let t = TempLog::new("list");
    for (k, v) in [("b", "2"), ("a", "1"), ("b", "3")] {
        t.kv(&["set", k, v]);
    }
    assert_eq!(out(&t.kv(&["list"])), "a\nb\n");
    assert_eq!(out(&t.kv(&["stats"])), "keys: 2, log lines: 3\n");
    t.kv(&["compact"]);
    assert_eq!(out(&t.kv(&["stats"])), "keys: 2, log lines: 2\n");
    assert_eq!(out(&t.kv(&["get", "b"])), "3\n");
}

#[test]
fn bad_usage_exits_two() {
    let t = TempLog::new("usage");
    let o = t.kv(&["frobnicate"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).starts_with("error: usage:"));
}

#[test]
fn log_file_is_human_readable() {
    let t = TempLog::new("format");
    t.kv(&["set", "a", "x y"]);
    t.kv(&["del", "a"]);
    assert_eq!(fs::read_to_string(&t.0).unwrap(), "set\ta\tx y\ndel\ta\n");
}

/// A write that fails halfway must not damage the log for the writes after it.
///
/// The test starts itself a second time, in a shell that limits the file size. In that
/// process the big value doesn't fit, so a part of its line is written, then an error comes.
#[cfg(unix)]
#[test]
fn failed_write_leaves_no_half_line() {
    const LOG: &str = "KV_TEST_LIMITED_LOG";
    if let Some(path) = std::env::var_os(LOG) {
        let mut store = Store::open(path).unwrap();
        store.set("a", "1").unwrap();
        let result = store.set("big", &"x".repeat(100_000));
        assert!(matches!(result, Err(KvError::Io(_))), "got {result:?}");
        assert_eq!((store.get("big"), store.log_entries()), (None, 1));
        store.set("b", "2").unwrap();
        return;
    }
    let t = TempLog::new("limited");
    let child = Command::new("sh")
        .args(["-c", "trap '' XFSZ; ulimit -f 8; exec \"$@\"", "sh"])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "failed_write_leaves_no_half_line"])
        .env(LOG, &t.0)
        .output()
        .unwrap();
    assert!(child.status.success(), "{}", out(&child));
    assert_eq!(fs::read_to_string(&t.0).unwrap(), "set\ta\t1\nset\tb\t2\n");
}
