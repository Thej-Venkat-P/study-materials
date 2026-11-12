//! Lesson 05 — Control flow (solutions).

/// Exercise 1: `if` is an expression, so it can be the whole body.
pub fn sign_word(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

/// Exercise 2: an inclusive range `1..=n`; an empty range gives a sum of 0 for n = 0.
pub fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

/// Exercise 3: `while` with a counter; stop as soon as the value reaches 1.
pub fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        steps += 1;
    }
    steps
}

/// Exercise 4: `loop` + `break value`; the loop is an expression that yields the answer.
pub fn first_power_of_two_above(limit: u32) -> u32 {
    let mut power = 1;
    loop {
        if power > limit {
            break power;
        }
        power *= 2;
    }
}

/// Exercise 5: a labelled `break` leaves both loops at once.
pub fn smallest_factor_pair(target: u32) -> Option<(u32, u32)> {
    let mut result = None;
    'outer: for a in 2..target {
        for b in a..target {
            if a * b == target {
                result = Some((a, b));
                break 'outer; // leaves BOTH loops
            }
            if a * b > target {
                break; // only the inner loop: a bigger b only makes the product bigger
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_sign_word() {
        assert_eq!(sign_word(-5), "negative");
        assert_eq!(sign_word(0), "zero");
        assert_eq!(sign_word(8), "positive");
    }

    #[test]
    fn ex2_sum_to() {
        assert_eq!(sum_to(0), 0);
        assert_eq!(sum_to(1), 1);
        assert_eq!(sum_to(10), 55);
    }

    #[test]
    fn ex3_collatz_steps() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    fn ex4_first_power_of_two_above() {
        assert_eq!(first_power_of_two_above(0), 1);
        assert_eq!(first_power_of_two_above(1), 2);
        assert_eq!(first_power_of_two_above(100), 128);
    }

    #[test]
    fn ex5_smallest_factor_pair() {
        assert_eq!(smallest_factor_pair(42), Some((2, 21)));
        assert_eq!(smallest_factor_pair(36), Some((2, 18)));
        assert_eq!(smallest_factor_pair(4), Some((2, 2)));
        assert_eq!(smallest_factor_pair(13), None);
        assert_eq!(smallest_factor_pair(1), None);
    }
}
