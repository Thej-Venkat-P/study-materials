//! Advanced lesson 03 example — associated types, operator overloading, supertraits,
//! fully qualified syntax, blanket implementations, marker traits and the newtype pattern.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin a03_advanced_traits

use std::fmt;
use std::ops::{Add, Mul};

// ---- 1. associated type vs generic parameter -------------------------------------------

/// Associated type: each implementor picks exactly ONE `Item`.
trait Stream {
    type Item;
    fn next_item(&mut self) -> Option<Self::Item>;
}

struct Evens(u32);

impl Stream for Evens {
    type Item = u32;
    fn next_item(&mut self) -> Option<u32> {
        self.0 += 2;
        Some(self.0)
    }
}

/// Generic parameter: one type may implement it MANY times, once per `T`.
trait ConvertTo<T> {
    fn convert(&self) -> T;
}

struct Celsius(f64);

impl ConvertTo<f64> for Celsius {
    fn convert(&self) -> f64 {
        self.0 * 9.0 / 5.0 + 32.0
    }
}

impl ConvertTo<String> for Celsius {
    fn convert(&self) -> String {
        format!("{:.1} degrees C", self.0)
    }
}

// ---- 2. operators ----------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;
    fn add(self, rhs: Point) -> Point {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

// A non-default right-hand side: Point * i32.
impl Mul<i32> for Point {
    type Output = Point;
    fn mul(self, k: i32) -> Point {
        Point {
            x: self.x * k,
            y: self.y * k,
        }
    }
}

#[derive(Debug)]
struct Millimeters(u32);
struct Meters(u32);

impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, rhs: Meters) -> Millimeters {
        Millimeters(self.0 + rhs.0 * 1000)
    }
}

// ---- 3. supertraits --------------------------------------------------------------------

trait Named {
    fn name(&self) -> String;
}

trait Greeter: Named + fmt::Display {
    fn greet(&self) -> String {
        // both supertrait methods are callable here
        format!("Hello, {}! ({})", self.name(), self)
    }
}

struct Robot;

impl Named for Robot {
    fn name(&self) -> String {
        "R2".to_string()
    }
}
impl fmt::Display for Robot {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "robot model 2")
    }
}
impl Greeter for Robot {}

// ---- 4. fully qualified syntax ---------------------------------------------------------

trait Pilot {
    fn fly(&self) -> String;
}
trait Wizard {
    fn fly(&self) -> String;
}
struct Human;
impl Pilot for Human {
    fn fly(&self) -> String {
        "captain speaking".to_string()
    }
}
impl Wizard for Human {
    fn fly(&self) -> String {
        "Up!".to_string()
    }
}
impl Human {
    fn fly(&self) -> String {
        "flapping arms".to_string()
    }
}

trait Animal {
    fn baby_name() -> String;
}
struct Dog;
impl Dog {
    fn baby_name() -> String {
        "Spot".to_string()
    }
}
impl Animal for Dog {
    fn baby_name() -> String {
        "puppy".to_string()
    }
}

// ---- 5. blanket impl + marker traits ---------------------------------------------------

trait Describe {
    fn describe(&self) -> String;
}

impl<T: fmt::Debug> Describe for T {
    fn describe(&self) -> String {
        format!("<<{:?}>>", self)
    }
}

/// A marker trait: no methods, it only labels types.
trait Validated {}
struct CleanInput;
impl Validated for CleanInput {}

fn store<T: Validated>(_value: &T) -> &'static str {
    "stored a validated value"
}

fn copy_check<T: Copy>(_value: &T) -> &'static str {
    "is Copy"
}

// ---- 6. newtype ------------------------------------------------------------------------

struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

fn main() {
    println!("== 1. associated type vs generic parameter ==");
    let mut evens = Evens(0);
    let first = evens.next_item();
    let second = evens.next_item();
    println!("  Evens yields {first:?} then {second:?} (one Item type: u32)");
    let c = Celsius(100.0);
    let as_f: f64 = c.convert();
    let as_text: String = c.convert();
    println!("  Celsius converts to f64 {as_f} and to String {as_text:?} (one impl per target)");

    println!("== 2. operator overloading ==");
    let p = Point { x: 1, y: 2 } + Point { x: 10, y: 20 };
    println!("  Point + Point = {p:?}");
    println!("  Point * 3     = {:?}", p * 3);
    println!("  500 mm + 2 m  = {:?}", Millimeters(500) + Meters(2));

    println!("== 3. supertraits ==");
    println!("  {}", Robot.greet());

    println!("== 4. fully qualified syntax ==");
    let h = Human;
    println!("  h.fly()           = {}", h.fly());
    println!("  Pilot::fly(&h)    = {}", Pilot::fly(&h));
    println!("  Wizard::fly(&h)   = {}", <Human as Wizard>::fly(&h));
    println!("  Dog::baby_name()  = {}", Dog::baby_name());
    println!("  <Dog as Animal>:: = {}", <Dog as Animal>::baby_name());

    println!("== 5. blanket impls and marker traits ==");
    println!("  42.describe()        = {}", 42.describe());
    println!("  \"hi\".describe()      = {}", "hi".describe());
    println!("  vec![1, 2].describe() = {}", vec![1, 2].describe());
    println!("  {}", store(&CleanInput));
    println!("  i32 {}", copy_check(&5));

    println!("== 6. the newtype pattern ==");
    let w = Wrapper(vec!["a".to_string(), "b".to_string()]);
    println!("  Wrapper displays as {w}");
}
