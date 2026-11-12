//! Lesson 08 example — structs, tuple and unit structs, `impl` blocks, derive, Debug printing.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 08_structs_and_methods

#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    email: String,
    age: u32,
    active: bool,
}

#[derive(Debug)]
struct Meters(f64); // tuple struct: fields have positions, not names

#[derive(Debug)]
struct Marker; // unit struct: no fields at all

#[derive(Debug, Clone, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // Associated function (no self): called as Rectangle::new(..)
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height } // field init shorthand
    }

    fn square(side: u32) -> Self {
        Self::new(side, side)
    }

    // &self: read only
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    // &mut self: change in place
    fn grow(&mut self, by: u32) {
        self.width += by;
        self.height += by;
    }

    // self: consume the value and return a new one
    fn into_square(self) -> Rectangle {
        let side = self.width.max(self.height);
        Rectangle::square(side)
    }
}

fn make_user(name: String, email: String) -> User {
    User {
        name, // shorthand: the parameter and the field share a name
        email,
        age: 18,
        active: true,
    }
}

fn main() {
    println!("== 1. a named struct ==");
    let mut u1 = make_user(String::from("Asha"), String::from("asha@example.com"));
    println!("  {} <{}>, age {}", u1.name, u1.email, u1.age);
    u1.age += 1; // allowed because `u1` is `mut`: mutability is per binding
    println!("  after a birthday: {}", u1.age);

    println!("== 2. struct update syntax ==");
    let u2 = User {
        name: String::from("Ben"),
        email: String::from("ben@example.com"),
        ..u1.clone() // the remaining fields come from a clone of u1
    };
    println!("  u2 = {u2:?}");
    println!("  u1 == u2? {}", u1 == u2);

    println!("== 3. tuple and unit structs ==");
    let d = Meters(12.5);
    println!("  {d:?} -> inner value {}", d.0);
    let m = Marker;
    println!("  {m:?}");

    println!("== 4. methods and associated functions ==");
    let mut r = Rectangle::new(3, 4);
    let big = Rectangle::square(5);
    println!("  area = {}", r.area());
    println!("  can {:?} hold {:?}? {}", big, r, big.can_hold(&r));
    r.grow(2);
    println!("  after grow(2): {r:?}, area {}", r.area());
    let sq = r.into_square(); // `r` is consumed here
    println!("  into_square: {sq:?}");

    println!("== 5. Debug printing: {{:?}} vs {{:#?}} ==");
    let small = Rectangle::new(1, 2);
    println!("  {small:?}");
    println!("{small:#?}");
    println!("  clone equals original: {}", small.clone() == small);

    println!("== 6. a method call is sugar for a function call ==");
    let rect = Rectangle::new(6, 7);
    println!(
        "  rect.area() = {}, Rectangle::area(&rect) = {}",
        rect.area(),
        Rectangle::area(&rect)
    );
}
