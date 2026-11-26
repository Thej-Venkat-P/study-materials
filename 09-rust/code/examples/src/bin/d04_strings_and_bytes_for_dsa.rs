//! DS lesson 04 — Strings and bytes for DSA.
//! Run: cargo run --release -p examples --bin d04_strings_and_bytes_for_dsa

#![allow(clippy::needless_range_loop)] // the index loop is the point of the timing comparison

use std::collections::HashMap;
use std::time::Instant;

fn is_anagram(s: &str, t: &str) -> bool {
    if s.len() != t.len() {
        return false;
    }
    let mut counts = [0i32; 26];
    for (a, b) in s.bytes().zip(t.bytes()) {
        counts[(a - b'a') as usize] += 1;
        counts[(b - b'a') as usize] -= 1;
    }
    counts.iter().all(|&c| c == 0)
}

fn is_palindrome(s: &str) -> bool {
    let b = s.as_bytes();
    let (mut i, mut j) = (0, b.len()); // half-open: compare b[i] with b[j - 1]
    while i + 1 < j {
        if !b[i].is_ascii_alphanumeric() {
            i += 1;
        } else if !b[j - 1].is_ascii_alphanumeric() {
            j -= 1;
        } else if !b[i].eq_ignore_ascii_case(&b[j - 1]) {
            return false;
        } else {
            i += 1;
            j -= 1;
        }
    }
    true
}

fn longest_unique_window(s: &str) -> usize {
    let mut last_seen = [usize::MAX; 128]; // index of the last occurrence of each ASCII byte
    let (mut start, mut best) = (0usize, 0usize);
    for (i, b) in s.bytes().enumerate() {
        let prev = last_seen[b as usize];
        if prev != usize::MAX && prev >= start {
            start = prev + 1; // jump the window start past the earlier copy
        }
        last_seen[b as usize] = i;
        best = best.max(i + 1 - start);
    }
    best
}

fn main() {
    println!("== 1. bytes and b'a' arithmetic ==");
    let s = "hello";
    let b = s.as_bytes();
    println!("  \"hello\".as_bytes() = {b:?}");
    println!("  b[1] = {} = b'e' ? {}", b[1], b[1] == b'e');
    println!("  b'e' - b'a' = {} (position in the alphabet)", b'e' - b'a');
    println!("  (b'a' + 3) as char = {:?}", (b'a' + 3) as char);
    println!(
        "  char::from(104u8) = {:?}, 'z' as u32 = {}",
        char::from(104u8),
        'z' as u32
    );
    println!(
        "  is_ascii_lowercase on b'q', b'Q', b'7': {} {} {}",
        b'q'.is_ascii_lowercase(),
        b'Q'.is_ascii_lowercase(),
        b'7'.is_ascii_lowercase()
    );
    println!("  digit value of b'7': {}", b'7' - b'0');

    println!("\n== 2. [usize; 26] counters ==");
    let mut counts = [0usize; 26];
    for b in "mississippi".bytes() {
        counts[(b - b'a') as usize] += 1;
    }
    let shown: Vec<String> = counts
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c > 0)
        .map(|(i, &c)| format!("{}={}", (b'a' + i as u8) as char, c))
        .collect();
    println!("  mississippi -> {}", shown.join(" "));
    println!(
        "  is_anagram(\"listen\", \"silent\") = {}",
        is_anagram("listen", "silent")
    );
    println!(
        "  is_anagram(\"rat\", \"car\")       = {}",
        is_anagram("rat", "car")
    );

    println!("\n== 3. UTF-8: chars are not bytes ==");
    let w = "héllo, 世界!";
    println!(
        "  {w:?}: len() = {} bytes, chars().count() = {}",
        w.len(),
        w.chars().count()
    );
    println!("  bytes of 'é': {:?}", "é".as_bytes());
    println!(
        "  char_indices: {:?}",
        w.char_indices().take(4).collect::<Vec<_>>()
    );
    println!(
        "  is_char_boundary(1) = {}, is_char_boundary(2) = {}",
        w.is_char_boundary(1),
        w.is_char_boundary(2)
    );
    println!(
        "  &w[0..1] = {:?}, w.get(0..2) = {:?}",
        &w[0..1],
        w.get(0..2)
    );
    println!(
        "  b'a' arithmetic on non-ASCII would be wrong; guard with is_ascii(): {} / {}",
        "abc".is_ascii(),
        w.is_ascii()
    );

    println!("\n== 4. chars().nth(i) is O(n); bytes()[i] is O(1) (machine-dependent) ==");
    let long: String = "a".repeat(20_000);
    let t = Instant::now();
    let mut hits = 0;
    for i in 0..long.len() {
        if long.chars().nth(i) == Some('a') {
            hits += 1;
        }
    }
    let t_chars = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let bytes = long.as_bytes();
    let mut hits2 = 0;
    for i in 0..bytes.len() {
        if bytes[i] == b'a' {
            hits2 += 1;
        }
    }
    let t_bytes = t.elapsed().as_secs_f64() * 1000.0;
    println!("  {hits} == {hits2}; chars().nth {t_chars:.2} ms vs as_bytes()[i] {t_bytes:.3} ms");

    println!("\n== 5. building strings ==");
    let mut out = String::with_capacity(16);
    out.push('R');
    out.push_str("ust");
    out += "!";
    println!(
        "  push / push_str / +=  -> {out:?} (len {}, capacity >= 16: {})",
        out.len(),
        out.capacity() >= 16
    );
    let rev: String = "stressed".chars().rev().collect();
    println!("  chars().rev().collect::<String>() = {rev:?}");
    let caesar: String = "hello"
        .bytes()
        .map(|b| ((b - b'a' + 3) % 26 + b'a') as char)
        .collect();
    println!("  caesar shift 3 = {caesar:?}");
    let v: Vec<u8> = vec![82, 117, 115, 116];
    println!("  String::from_utf8(vec) = {:?}", String::from_utf8(v));
    println!(
        "  String::from_utf8(vec![0xff]).is_err() = {}",
        String::from_utf8(vec![0xff]).is_err()
    );
    println!(
        "  from_utf8_lossy(&[72, 0xff, 105]) = {:?}",
        String::from_utf8_lossy(&[72, 0xff, 105])
    );
    let words = ["to", "be", "or"];
    println!(
        "  join: {:?}, concat: {:?}, repeat: {:?}",
        words.join(" "),
        words.concat(),
        "ab".repeat(3)
    );
    let label = format!("{}-{:03}", "id", 7);
    println!("  format!: {label}");

    println!("\n== 6. patterns ==");
    println!(
        "  is_palindrome(\"A man, a plan, a canal: Panama\") = {}",
        is_palindrome("A man, a plan, a canal: Panama")
    );
    println!(
        "  is_palindrome(\"race a car\") = {}",
        is_palindrome("race a car")
    );
    for s in ["abcabcbb", "bbbbb", "pwwkew", ""] {
        println!(
            "  longest substring without repeats in {s:?} = {}",
            longest_unique_window(s)
        );
    }
    let mut groups: HashMap<[u8; 26], Vec<&str>> = HashMap::new();
    for w in ["eat", "tea", "tan", "ate", "nat", "bat"] {
        let mut key = [0u8; 26];
        for b in w.bytes() {
            key[(b - b'a') as usize] += 1;
        }
        groups.entry(key).or_default().push(w); // an array is a valid HashMap key
    }
    let mut lists: Vec<Vec<&str>> = groups.into_values().collect();
    lists.sort();
    println!("  group anagrams (arrays as keys, sorted for display): {lists:?}");
    let text = "the quick brown fox";
    let first = text.split(' ').next().unwrap();
    println!("  slices are views: first word {first:?} borrows from the text, no copy");
}
