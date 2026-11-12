//! Lesson 12 example — modules, visibility, paths, `use`, re-exports, in one file.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 12_modules_crates_and_cargo
//!
//! Real projects put each module in its own file (`mod geometry;` loads `geometry.rs`);
//! here the modules are written inline so the whole tour fits in one file.

mod geometry {
    //! A module can have its own doc comment too.

    pub mod shapes {
        /// `pub` on the struct, but NOT on the field: only code inside `shapes` can set `side`.
        #[derive(Debug)]
        pub struct Square {
            side: f64,
        }

        impl Square {
            pub fn new(side: f64) -> Square {
                Square { side }
            }

            pub fn side(&self) -> f64 {
                self.side
            }

            pub fn area(&self) -> f64 {
                self.side * self.side
            }
        }

        pub fn unit() -> Square {
            // `super::` goes up one module: here, to `geometry`.
            Square::new(super::UNIT)
        }
    }

    pub const UNIT: f64 = 1.0;

    // Private: visible inside `geometry` and its children, invisible outside.
    fn secret_scale() -> f64 {
        2.0
    }

    // `pub(crate)`: visible anywhere in this crate, but not to other crates.
    pub(crate) fn scaled(s: &shapes::Square) -> shapes::Square {
        shapes::Square::new(s.side() * secret_scale())
    }
}

mod greetings {
    pub fn hello(name: &str) -> String {
        format!("hello, {name}")
    }

    pub mod formal {
        pub fn hello(name: &str) -> String {
            // `super::hello` is the parent's function of the same name.
            format!("{} (formally: good day, {name})", super::hello(name))
        }
    }
}

// Bring names into scope with `use`.
use geometry::shapes::{self, Square};
use greetings::formal::hello as formal_hello; // rename on import with `as`

// Re-export: make a deep path available under a short one.
pub use geometry::shapes::unit as unit_square;

fn main() {
    println!("== 1. paths: absolute, relative, super ==");
    let a = geometry::shapes::Square::new(3.0); // relative to this file's root module
    let b = crate::geometry::shapes::Square::new(4.0); // absolute: starts at `crate`
    println!("  a = {a:?}, area {}", a.area());
    println!("  b.side() = {}, area {}", b.side(), b.area());
    println!("  unit via super::UNIT: {:?}", shapes::unit());

    println!("== 2. use brings names into scope ==");
    let s = Square::new(2.0);
    println!("  Square::new(2.0).area() = {}", s.area());
    println!("  re-exported unit_square() = {:?}", unit_square());

    println!("== 3. the same name in two modules ==");
    println!("  {}", greetings::hello("Asha"));
    println!("  {}", formal_hello("Asha"));

    println!("== 4. privacy ==");
    let big = geometry::scaled(&s); // pub(crate): fine inside this crate
    println!("  scaled square: side {}", big.side());
    // geometry::secret_scale();   // error[E0603]: function `secret_scale` is private
    // println!("{}", s.side);      // error[E0616]: field `side` of struct `Square` is private
    println!("  (the two commented-out lines above do not compile)");

    println!("== 5. what the standard library looks like ==");
    use std::collections::{BTreeSet, HashMap}; // a nested path, two names
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("answer", 42);
    let set: BTreeSet<i32> = [3, 1, 2].into_iter().collect();
    println!("  {m:?} {set:?} max = {}", std::cmp::max(3, 9));
}
