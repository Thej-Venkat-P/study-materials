//! Intermediate lesson 02 example — defining and implementing traits, bounds, `impl Trait`,
//! derive, `Display`/`From`/`Default`/`Add`, and a first look at trait objects.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin i02_traits

use std::collections::HashSet;
use std::fmt;
use std::ops::Add;

/// A trait: a named set of abilities. Two methods are required, one has a default body.
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;

    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

struct Square {
    side: f64,
}

struct Circle {
    radius: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn name(&self) -> String {
        String::from("square")
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    fn name(&self) -> String {
        String::from("circle")
    }
    // Override the default.
    fn describe(&self) -> String {
        format!("round thing, radius {}", self.radius)
    }
}

/// `impl Trait` in argument position: "anything that is a Shape".
fn print_area(shape: &impl Shape) {
    println!("  area = {:.3}", shape.area());
}

/// The same thing spelled with an explicit bound.
fn total_area<T: Shape>(items: &[T]) -> f64 {
    let mut total = 0.0;
    for item in items {
        total += item.area();
    }
    total
}

/// A `where` clause keeps long bounds readable.
fn bigger_name<A, B>(a: &A, b: &B) -> String
where
    A: Shape,
    B: Shape,
{
    if a.area() >= b.area() {
        a.name()
    } else {
        b.name()
    }
}

/// `impl Trait` in return position: the caller only knows "some Shape".
fn unit_square() -> impl Shape {
    Square { side: 1.0 }
}

/// Derive writes the boring trait implementations for you.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Version {
    major: u32,
    minor: u32,
}

/// Implement `Display` by hand: the user-facing text.
struct Celsius(f64);

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1} C", self.0)
    }
}

struct Fahrenheit(f64);

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Celsius {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    println!("== 1. a trait with a default method ==");
    let sq = Square { side: 2.0 };
    let c = Circle { radius: 1.0 };
    println!("  {}", sq.describe());
    println!("  {}", c.describe());

    println!("== 2. trait bounds, impl Trait and where ==");
    print_area(&sq);
    println!(
        "  total_area of two squares = {}",
        total_area(&[Square { side: 1.0 }, Square { side: 3.0 }])
    );
    println!("  bigger_name = {}", bigger_name(&sq, &c));
    println!("  returned impl Shape: {}", unit_square().describe());

    println!("== 3. derive ==");
    let v1 = Version { major: 1, minor: 4 };
    let v2 = Version {
        major: 1,
        minor: 10,
    };
    println!("  {:?} < {:?} is {}", v1, v2, v1 < v2);
    println!("  clone equals original: {}", v1.clone() == v1);
    println!("  default: {:?}", Version::default());
    let mut seen = HashSet::new();
    seen.insert(v1.clone());
    seen.insert(v1.clone());
    println!(
        "  hashing: set size after inserting v1 twice = {}",
        seen.len()
    );
    println!("  pretty debug:\n{:#?}", v2);

    println!("== 4. Display, From/Into, Add ==");
    let boiling: Celsius = Fahrenheit(212.0).into();
    println!("  212 F is {boiling}");
    println!(
        "  to_string comes free with Display: {:?}",
        Celsius(21.55).to_string()
    );
    let p = Point { x: 1, y: 2 } + Point { x: 10, y: 20 };
    println!("  Point + Point = {p:?}");

    println!("== 5. trait objects: different types, one list ==");
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Square { side: 1.5 }),
        Box::new(Circle { radius: 2.0 }),
    ];
    for s in &shapes {
        println!("  {}", s.describe());
    }
    println!(
        "  Box<dyn Shape> is a fat pointer: {} bytes (a thin one is {})",
        size_of::<Box<dyn Shape>>(),
        size_of::<Box<Square>>()
    );
}
