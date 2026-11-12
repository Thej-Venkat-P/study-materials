//! Intermediate lesson 09 example — idiomatic Rust: newtype, builder, `Default`, conversions,
//! `Option`/`Result` combinators, iterator style, borrowing in APIs, RAII with `Drop`, and
//! typestate.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin i09_idiomatic_rust_and_patterns

use std::collections::HashMap;
use std::marker::PhantomData;

// ---------- 1. newtype ----------
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Meters {
        Meters(f.0 * 0.3048)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct UserId(u32);

fn total_length(parts: &[Meters]) -> Meters {
    Meters(parts.iter().map(|m| m.0).sum())
}

// ---------- 2. Default and the builder ----------
#[derive(Debug, Clone, PartialEq)]
struct Server {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

impl Default for Server {
    fn default() -> Self {
        Server {
            host: "localhost".to_string(),
            port: 8080,
            workers: 4,
            tls: false,
        }
    }
}

#[derive(Default)]
struct ServerBuilder {
    host: Option<String>,
    port: Option<u16>,
    workers: Option<usize>,
    tls: bool,
}

impl ServerBuilder {
    fn host(mut self, host: &str) -> Self {
        self.host = Some(host.to_string());
        self
    }

    fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    fn workers(mut self, workers: usize) -> Self {
        self.workers = Some(workers);
        self
    }

    fn tls(mut self, tls: bool) -> Self {
        self.tls = tls;
        self
    }

    fn build(self) -> Result<Server, String> {
        let defaults = Server::default();
        let port = self.port.unwrap_or(defaults.port);
        if port == 0 {
            return Err("port must not be 0".to_string());
        }
        Ok(Server {
            host: self.host.unwrap_or(defaults.host),
            port,
            workers: self.workers.unwrap_or(defaults.workers),
            tls: self.tls,
        })
    }
}

// ---------- 3. conversions ----------
#[derive(Debug, PartialEq)]
struct Percent(u8);

impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if (0..=100).contains(&value) {
            Ok(Percent(value as u8))
        } else {
            Err(format!("{value} is not between 0 and 100"))
        }
    }
}

fn shout(text: impl AsRef<str>) -> String {
    text.as_ref().to_uppercase()
}

// The payloads are only shown through `Debug`, which the dead-code check ignores.
#[allow(dead_code)]
#[derive(Debug)]
enum AppError {
    Parse(std::num::ParseIntError),
    Negative(i64),
}

impl From<std::num::ParseIntError> for AppError {
    fn from(e: std::num::ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

fn parse_positive(text: &str) -> Result<i64, AppError> {
    let n: i64 = text.trim().parse()?; // `?` converts ParseIntError into AppError via From
    if n < 0 {
        return Err(AppError::Negative(n));
    }
    Ok(n)
}

// ---------- 6. borrowing in APIs ----------
fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn average(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

// ---------- 7. RAII ----------
struct Transaction {
    name: &'static str,
    committed: bool,
}

impl Transaction {
    fn begin(name: &'static str) -> Self {
        println!("  begin {name}");
        Transaction {
            name,
            committed: false,
        }
    }

    fn commit(mut self) {
        self.committed = true;
        println!("  commit {}", self.name);
    } // `self` is dropped here; the flag says "no rollback needed"
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if !self.committed {
            println!("  rollback {}", self.name);
        }
    }
}

fn risky(fail: bool) -> Result<(), String> {
    let tx = Transaction::begin("order");
    if fail {
        return Err("payment declined".to_string()); // early return: tx rolls back by itself
    }
    tx.commit();
    Ok(())
}

// ---------- 8. typestate ----------
struct Open;
struct Closed;

struct Door<State> {
    opened_times: u32,
    _state: PhantomData<State>,
}

impl Door<Closed> {
    fn new() -> Self {
        Door {
            opened_times: 0,
            _state: PhantomData,
        }
    }

    fn open(self) -> Door<Open> {
        Door {
            opened_times: self.opened_times + 1,
            _state: PhantomData,
        }
    }
}

impl Door<Open> {
    fn close(self) -> Door<Closed> {
        Door {
            opened_times: self.opened_times,
            _state: PhantomData,
        }
    }
}

fn main() {
    println!("== 1. newtype: same data, different meaning ==");
    let feet = Feet(10.0);
    let meters: Meters = feet.into();
    println!("  10 ft = {meters:?}");
    println!(
        "  total = {:?}",
        total_length(&[Meters(1.5), Meters::from(Feet(3.0))])
    );
    let user = UserId(7);
    println!("  {user:?} is a distinct type from a plain u32: {}", user.0);

    println!("== 2. Default, struct update and the builder ==");
    let custom = Server {
        port: 9000,
        tls: true,
        ..Default::default()
    };
    println!("  struct update: {custom:?}");
    let built = ServerBuilder::default()
        .host("example.org")
        .port(443)
        .tls(true)
        .build();
    println!("  builder:       {built:?}");
    println!(
        "  bad builder:   {:?}",
        ServerBuilder::default().port(0).workers(2).build()
    );

    println!("== 3. From, TryFrom, AsRef and ? ==");
    println!("  Percent::try_from(42)  = {:?}", Percent::try_from(42));
    println!("  Percent::try_from(142) = {:?}", Percent::try_from(142));
    let p: Result<Percent, _> = 7.try_into();
    println!("  7.try_into()           = {p:?}");
    println!(
        "  shout(\"abc\") = {}, shout(String::from(\"xyz\")) = {}",
        shout("abc"),
        shout(String::from("xyz"))
    );
    println!("  parse_positive(\"12\")  = {:?}", parse_positive("12"));
    println!("  parse_positive(\"x\")   = {:?}", parse_positive("x"));
    println!("  parse_positive(\"-3\")  = {:?}", parse_positive("-3"));

    println!("== 4. Option and Result combinators ==");
    let mut ages: HashMap<String, String> = HashMap::new();
    ages.insert("ada".to_string(), "36".to_string());
    ages.insert("bob".to_string(), "n/a".to_string());
    for name in ["ada", "bob", "cy"] {
        let next = ages
            .get(name)
            .and_then(|s| s.parse::<u32>().ok())
            .map(|age| age + 1);
        println!("  {name}: next year = {next:?}");
    }
    let maybe: Option<&str> = Some("5");
    println!(
        "  filter/map/unwrap_or: {}",
        maybe.map(|s| s.len()).filter(|&n| n > 0).unwrap_or(0)
    );
    println!("  ok_or:  {:?}", None::<i32>.ok_or("missing"));
    println!(
        "  map_err: {:?}",
        "x".parse::<i32>().map_err(|e| e.to_string())
    );
    println!(
        "  unwrap_or_default: {:?}",
        "x".parse::<i32>().unwrap_or_default()
    );
    let all: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "oops", "3"]
        .iter()
        .map(|s| s.parse::<i32>())
        .collect();
    println!("  collect into Result: {all:?} / {bad:?}");

    println!("== 5. iterator style versus index loops ==");
    let data = [3, 8, 1, 9, 4];
    let mut total_loop = 0;
    #[allow(clippy::needless_range_loop)] // deliberately the index-loop version
    for i in 0..data.len() {
        if data[i] % 2 == 0 {
            total_loop += data[i] * data[i];
        }
    }
    let total_iter: i32 = data.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum();
    println!("  sum of even squares: loop = {total_loop}, iterator = {total_iter}");
    let rising = data.windows(2).filter(|w| w[1] > w[0]).count();
    println!("  rising steps (windows): {rising}");
    for (i, x) in data.iter().enumerate().skip(3) {
        print!("  [{i}]={x}");
    }
    println!();

    println!("== 6. borrow in APIs: &str and &[T] ==");
    let owned = String::from("take what you need");
    println!(
        "  count_words(&owned) = {}, count_words(\"a b\") = {}",
        count_words(&owned),
        count_words("a b")
    );
    let v = vec![1.0, 2.0, 6.0];
    println!(
        "  average(&v) = {:?}, average(&[]) = {:?}",
        average(&v),
        average(&[])
    );

    println!("== 7. RAII: cleanup that cannot be forgotten ==");
    println!("  risky(false) -> {:?}", risky(false));
    println!("  risky(true)  -> {:?}", risky(true));

    println!("== 8. typestate: illegal states do not compile ==");
    let door = Door::new(); // Door<Closed>
    let door = door.open(); // Door<Open>
    let door = door.close(); // Door<Closed> again
    let door = door.open();
    println!("  opened {} times; it is open now", door.opened_times);
    println!(
        "  size of Door<Open> = {} bytes (the state costs nothing)",
        std::mem::size_of::<Door<Open>>()
    );
}
