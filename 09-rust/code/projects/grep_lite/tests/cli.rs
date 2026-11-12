//! Integration tests: run the real compiled binary and check output and exit codes.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// A fresh temporary folder per test, removed at the end of the test.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("grep_lite_{name}_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn file(&self, name: &str, content: &str) -> String {
        let p = self.0.join(name);
        fs::write(&p, content).unwrap();
        p.to_string_lossy().into_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grep_lite"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn grep_prints_matching_lines_and_exits_zero() {
    let s = Scratch::new("match");
    let f = s.file("a.txt", "apple\nbanana\ncherry\n");
    let o = run(&["grep", "an", &f]);
    assert_eq!(stdout(&o), "banana\n");
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn grep_without_match_exits_one() {
    let s = Scratch::new("nomatch");
    let f = s.file("a.txt", "apple\n");
    let o = run(&["grep", "zzz", &f]);
    assert_eq!(stdout(&o), "");
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn grep_flags_combine() {
    let s = Scratch::new("flags");
    let f = s.file("a.txt", "Apple\nbanana\nAPRICOT\n");
    let o = run(&["grep", "-i", "-n", "ap", &f]);
    assert_eq!(stdout(&o), "1:Apple\n3:APRICOT\n");
    let o = run(&["grep", "-c", "-v", "an", &f]);
    assert_eq!(stdout(&o), "2\n");
}

#[test]
fn several_files_get_a_filename_prefix() {
    let s = Scratch::new("many");
    let a = s.file("a.txt", "hello\n");
    let b = s.file("b.txt", "hello world\n");
    let o = run(&["grep", "hello", &a, &b]);
    let out = stdout(&o);
    assert!(out.contains("a.txt:hello\n"));
    assert!(out.contains("b.txt:hello world\n"));
}

#[test]
fn missing_file_reports_on_stderr_and_exits_two() {
    let o = run(&["grep", "x", "no_such_file_here.txt"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stdout(&o).is_empty());
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.starts_with("error: cannot read no_such_file_here.txt"));
}

#[test]
fn wc_counts_and_totals() {
    let s = Scratch::new("wc");
    let a = s.file("a.txt", "one two\nthree\n");
    let b = s.file("b.txt", "four\n");
    let o = run(&["wc", &a, &b]);
    let out = stdout(&o);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].trim_start().starts_with("2       3      14"));
    assert!(lines[2].trim_start().starts_with("3       4      19 total"));
}

#[test]
fn bad_usage_exits_two_with_usage_text() {
    let o = run(&["grep", "only-a-pattern"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("Usage"));
}
