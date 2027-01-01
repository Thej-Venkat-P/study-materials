//! `kv_store`: a tiny persistent key-value store built on an **append-only log**.
//!
//! Every change is appended to a text file as one line:
//!
//! ```text
//! set<TAB>key<TAB>value
//! del<TAB>key
//! ```
//!
//! The whole current state also lives in a `HashMap` in memory. Opening a store
//! *replays* the log to rebuild that map; [`Store::compact`] rewrites the log so it
//! holds one line per live key. Only the standard library is used.

use std::collections::HashMap;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Everything that can go wrong. Written by hand (no `thiserror`) so you can see
/// exactly what the derive saves you from.
#[derive(Debug)]
pub enum KvError {
    /// The log or its folder could not be read or written.
    Io(io::Error),
    /// A line in the middle of the log is not understood.
    Corrupt { line: usize, reason: String },
    /// Keys must not be empty.
    EmptyKey,
    /// The command line was wrong; the text is a usage message.
    Usage(String),
}

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KvError::Io(e) => write!(f, "I/O error: {e}"),
            KvError::Corrupt { line, reason } => write!(f, "corrupt log at line {line}: {reason}"),
            KvError::EmptyKey => write!(f, "the key must not be empty"),
            KvError::Usage(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for KvError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            KvError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for KvError {
    fn from(e: io::Error) -> Self {
        KvError::Io(e)
    }
}

/// Escapes backslash, tab, newline and carriage return so a value fits on one line.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

/// Reverses [`escape`]. Returns `None` for a dangling or unknown escape sequence.
pub fn unescape(s: &str) -> Option<String> {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next()? {
            '\\' => out.push('\\'),
            't' => out.push('\t'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            _ => return None,
        }
    }
    Some(out)
}

/// One decoded log line.
#[derive(Debug, PartialEq, Eq)]
enum Entry {
    Set(String, String),
    Del(String),
}

fn parse_line(line: &str) -> Result<Entry, String> {
    let mut parts = line.split('\t');
    let bad = |what: &str| what.to_string();
    match parts.next() {
        Some("set") => {
            let (Some(k), Some(v), None) = (parts.next(), parts.next(), parts.next()) else {
                return Err(bad("a set line needs exactly a key and a value"));
            };
            let k = unescape(k).ok_or_else(|| bad("bad escape in key"))?;
            let v = unescape(v).ok_or_else(|| bad("bad escape in value"))?;
            Ok(Entry::Set(k, v))
        }
        Some("del") => {
            let (Some(k), None) = (parts.next(), parts.next()) else {
                return Err(bad("a del line needs exactly a key"));
            };
            Ok(Entry::Del(
                unescape(k).ok_or_else(|| bad("bad escape in key"))?,
            ))
        }
        _ => Err(bad("unknown record type")),
    }
}

/// A persistent key-value store.
#[derive(Debug)]
pub struct Store {
    map: HashMap<String, String>,
    path: PathBuf,
    log: File,
    entries: usize,
}

impl Store {
    /// Opens (or creates) the store in `path` and replays the log.
    ///
    /// A final line without a newline is a **torn write** (the program died while
    /// appending). It is dropped and the file is cut back to the last complete line.
    pub fn open(path: impl AsRef<Path>) -> Result<Store, KvError> {
        let path = path.as_ref().to_path_buf();
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        let complete_len = text.rfind('\n').map_or(0, |i| i + 1);
        let mut map = HashMap::new();
        let mut entries = 0;
        for (i, line) in text[..complete_len].lines().enumerate() {
            match parse_line(line).map_err(|reason| KvError::Corrupt {
                line: i + 1,
                reason,
            })? {
                Entry::Set(k, v) => {
                    map.insert(k, v);
                }
                Entry::Del(k) => {
                    map.remove(&k);
                }
            }
            entries += 1;
        }
        let log = OpenOptions::new().create(true).append(true).open(&path)?;
        if complete_len < text.len() {
            log.set_len(complete_len as u64)?;
        }
        Ok(Store {
            map,
            path,
            log,
            entries,
        })
    }

    /// The value stored under `key`, if any.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    /// Stores `value` under `key`, appending to the log **before** changing memory.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), KvError> {
        if key.is_empty() {
            return Err(KvError::EmptyKey);
        }
        self.append(&format!("set\t{}\t{}\n", escape(key), escape(value)))?;
        self.map.insert(key.to_string(), value.to_string());
        Ok(())
    }

    /// Removes `key`; returns whether it existed. Deleting a missing key writes nothing.
    pub fn delete(&mut self, key: &str) -> Result<bool, KvError> {
        if !self.map.contains_key(key) {
            return Ok(false);
        }
        self.append(&format!("del\t{}\n", escape(key)))?;
        self.map.remove(key);
        Ok(true)
    }

    /// Appends one complete line to the log (`writeln!` on a `File` writes it in pieces).
    ///
    /// If the write fails halfway (disk full), the file is cut back to its old length.
    /// Otherwise the next line would be glued to the half one.
    fn append(&mut self, line: &str) -> Result<(), KvError> {
        let old_len = self.log.metadata()?.len();
        if let Err(e) = self.log.write_all(line.as_bytes()) {
            self.log.set_len(old_len)?;
            return Err(e.into());
        }
        self.entries += 1;
        Ok(())
    }

    /// Number of live keys.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// True when no key is stored.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Number of lines currently in the log (live and obsolete).
    pub fn log_entries(&self) -> usize {
        self.entries
    }

    /// All keys in sorted order.
    pub fn keys(&self) -> Vec<&str> {
        let mut keys: Vec<&str> = self.map.keys().map(String::as_str).collect();
        keys.sort_unstable();
        keys
    }

    /// Rewrites the log so it holds one `set` line per live key.
    ///
    /// The new log is written to `<file>.tmp` and then **renamed over** the old one, so
    /// a crash leaves either the complete old log or the complete new log.
    pub fn compact(&mut self) -> Result<(), KvError> {
        let mut tmp_name = self.path.clone().into_os_string();
        tmp_name.push(".tmp");
        let tmp = PathBuf::from(tmp_name);
        {
            let mut out = File::create(&tmp)?;
            for key in self.keys() {
                writeln!(out, "set\t{}\t{}", escape(key), escape(&self.map[key]))?;
            }
            out.sync_all()?;
        }
        fs::rename(&tmp, &self.path)?;
        self.log = OpenOptions::new().append(true).open(&self.path)?;
        self.entries = self.map.len();
        Ok(())
    }
}

/// A command given on the command line.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Set(String, String),
    Get(String),
    Del(String),
    List,
    Compact,
    Stats,
}

const USAGE: &str = "usage: kv <FILE> set KEY VALUE | get KEY | del KEY | list | compact | stats";

/// Parses `["set", "k", "v"]`-style words into a [`Command`].
pub fn parse_command(words: &[String]) -> Result<Command, KvError> {
    let usage = || KvError::Usage(USAGE.to_string());
    let rest: Vec<&str> = words.iter().map(String::as_str).collect();
    match rest.as_slice() {
        ["set", k, v] => Ok(Command::Set(k.to_string(), v.to_string())),
        ["get", k] => Ok(Command::Get(k.to_string())),
        ["del", k] => Ok(Command::Del(k.to_string())),
        ["list"] => Ok(Command::List),
        ["compact"] => Ok(Command::Compact),
        ["stats"] => Ok(Command::Stats),
        _ => Err(usage()),
    }
}

/// Executes `cmd`, writing results to `out`. Returns the exit code: `0` success,
/// `1` for a `get`/`del` of a missing key.
pub fn execute<W: Write>(store: &mut Store, cmd: Command, out: &mut W) -> Result<u8, KvError> {
    match cmd {
        Command::Set(k, v) => store.set(&k, &v)?,
        Command::Get(k) => match store.get(&k) {
            Some(v) => writeln!(out, "{v}")?,
            None => return Ok(1),
        },
        Command::Del(k) => {
            if !store.delete(&k)? {
                return Ok(1);
            }
        }
        Command::List => {
            for k in store.keys() {
                writeln!(out, "{k}")?;
            }
        }
        Command::Compact => store.compact()?,
        Command::Stats => writeln!(
            out,
            "keys: {}, log lines: {}",
            store.len(),
            store.log_entries()
        )?,
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unique temp file path that is removed when dropped.
    struct TempLog(PathBuf);

    impl TempLog {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!("kv_unit_{name}_{}.log", std::process::id()));
            let _ = fs::remove_file(&p);
            TempLog(p)
        }
    }

    impl Drop for TempLog {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
            let mut tmp = self.0.clone().into_os_string();
            tmp.push(".tmp");
            let _ = fs::remove_file(tmp);
        }
    }

    #[test]
    fn escape_round_trips() {
        for s in [
            "plain",
            "a\tb",
            "line1\nline2",
            "back\\slash",
            "\\n",
            "",
            "é\r\n",
        ] {
            assert_eq!(unescape(&escape(s)).as_deref(), Some(s));
        }
        assert_eq!(unescape("bad\\"), None);
        assert_eq!(unescape("bad\\x"), None);
    }

    #[test]
    fn set_get_delete_in_memory() {
        let t = TempLog::new("basic");
        let mut s = Store::open(&t.0).unwrap();
        assert!(s.is_empty());
        s.set("a", "1").unwrap();
        s.set("a", "2").unwrap();
        assert_eq!(s.get("a"), Some("2"));
        assert!(s.delete("a").unwrap());
        assert!(!s.delete("a").unwrap());
        assert_eq!(s.get("a"), None);
    }

    #[test]
    fn data_survives_reopening() {
        let t = TempLog::new("persist");
        {
            let mut s = Store::open(&t.0).unwrap();
            s.set("name", "Ada Lovelace").unwrap();
            s.set("tmp", "x").unwrap();
            s.delete("tmp").unwrap();
            s.set("multi", "two\nlines\twith tab").unwrap();
        }
        let s = Store::open(&t.0).unwrap();
        assert_eq!(s.get("name"), Some("Ada Lovelace"));
        assert_eq!(s.get("tmp"), None);
        assert_eq!(s.get("multi"), Some("two\nlines\twith tab"));
        assert_eq!(s.log_entries(), 4);
    }

    #[test]
    fn empty_key_is_rejected() {
        let t = TempLog::new("emptykey");
        let mut s = Store::open(&t.0).unwrap();
        assert!(matches!(s.set("", "v"), Err(KvError::EmptyKey)));
    }

    #[test]
    fn torn_last_line_is_dropped_and_file_repaired() {
        let t = TempLog::new("torn");
        fs::write(&t.0, "set\ta\t1\nset\tb\t2\nset\tc\t").unwrap();
        let mut s = Store::open(&t.0).unwrap();
        assert_eq!(s.get("a"), Some("1"));
        assert_eq!(s.get("c"), None);
        s.set("d", "4").unwrap();
        drop(s);
        assert_eq!(
            fs::read_to_string(&t.0).unwrap(),
            "set\ta\t1\nset\tb\t2\nset\td\t4\n"
        );
    }

    #[test]
    fn corrupt_middle_line_is_an_error_with_line_number() {
        let t = TempLog::new("corrupt");
        fs::write(&t.0, "set\ta\t1\nbogus\nset\tb\t2\n").unwrap();
        match Store::open(&t.0) {
            Err(KvError::Corrupt { line, .. }) => assert_eq!(line, 2),
            other => panic!("expected Corrupt, got {other:?}"),
        }
    }

    #[test]
    fn compact_shrinks_the_log_and_keeps_data() {
        let t = TempLog::new("compact");
        let mut s = Store::open(&t.0).unwrap();
        for i in 0..50 {
            s.set("counter", &i.to_string()).unwrap();
        }
        s.set("other", "x").unwrap();
        s.delete("other").unwrap();
        assert_eq!(s.log_entries(), 52);
        s.compact().unwrap();
        assert_eq!(s.log_entries(), 1);
        s.set("after", "ok").unwrap();
        drop(s);
        let s = Store::open(&t.0).unwrap();
        assert_eq!(s.get("counter"), Some("49"));
        assert_eq!(s.get("after"), Some("ok"));
        assert_eq!(s.keys(), ["after", "counter"]);
    }

    #[test]
    fn parse_command_accepts_and_rejects() {
        let w = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(
            parse_command(&w("set k v")).unwrap(),
            Command::Set("k".into(), "v".into())
        );
        assert_eq!(parse_command(&w("list")).unwrap(), Command::List);
        assert!(parse_command(&w("set onlykey")).is_err());
        assert!(parse_command(&w("frobnicate")).is_err());
    }
}
