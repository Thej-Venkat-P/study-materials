//! DS lesson 02 — Vec and slices internals.
//! Run: cargo run --release -p examples --bin d02_vec_and_slices_internals

// Index loops and `vec!` on tiny data are deliberate here: the lesson is about Vec and indexing.
#![allow(
    clippy::needless_range_loop,
    clippy::useless_vec,
    clippy::vec_init_then_push
)]
use std::cmp::Reverse;
use std::mem::size_of;
use std::time::Instant;

fn main() {
    println!("== 1. layout: three words on the stack ==");
    println!(
        "  size_of::<Vec<i32>>()  = {} bytes (pointer + len + capacity)",
        size_of::<Vec<i32>>()
    );
    println!(
        "  size_of::<&[i32]>()    = {} bytes (pointer + len)",
        size_of::<&[i32]>()
    );
    println!(
        "  size_of::<[i32; 4]>()  = {} bytes (just the items)",
        size_of::<[i32; 4]>()
    );
    let v = vec![10, 20, 30];
    println!(
        "  vec![10, 20, 30]: len = {}, capacity = {}",
        v.len(),
        v.capacity()
    );

    println!("\n== 2. growth: capacity at each reallocation (std keeps this unspecified) ==");
    let mut v: Vec<i32> = Vec::new();
    let mut caps = vec![v.capacity()];
    for i in 0..1000 {
        v.push(i);
        if v.capacity() != *caps.last().unwrap() {
            caps.push(v.capacity());
        }
    }
    println!("  Vec<i32>, pushing 0..1000: {caps:?}");
    let mut bytes: Vec<u8> = Vec::new();
    bytes.push(1);
    println!("  Vec<u8> after one push: capacity {}", bytes.capacity());
    let mut w: Vec<i32> = Vec::with_capacity(10);
    println!(
        "  with_capacity(10): len {}, capacity {}",
        w.len(),
        w.capacity()
    );
    w.extend(0..3);
    w.shrink_to_fit();
    println!(
        "  after 3 pushes + shrink_to_fit: capacity {}",
        w.capacity()
    );

    println!("\n== 3. reallocations: pushing 1_000_000 items (machine-dependent time) ==");
    for pre in [false, true] {
        let t = Instant::now();
        let mut v: Vec<u64> = if pre {
            Vec::with_capacity(1_000_000)
        } else {
            Vec::new()
        };
        let mut moves = 0;
        let mut cap = v.capacity();
        for i in 0..1_000_000u64 {
            v.push(i);
            if v.capacity() != cap {
                moves += 1;
                cap = v.capacity();
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!(
            "  with_capacity = {pre:<5}: {moves:>2} reallocations, {ms:>6.2} ms, final len {}",
            v.len()
        );
    }

    println!("\n== 4. the cost of the ends and the middle ==");
    let mut v = vec![1, 2, 3, 4, 5];
    v.insert(1, 99); // shifts 4 items right
    println!("  insert(1, 99)    -> {v:?}");
    let r = v.remove(1); // shifts 4 items left
    println!("  remove(1) = {r}   -> {v:?}");
    let s = v.swap_remove(0); // O(1): the last item fills the hole
    println!("  swap_remove(0) = {s} -> {v:?} (order changed, O(1))");

    println!("\n== 5. slices: windows into a Vec ==");
    let data = vec![1, 2, 3, 4, 5, 6];
    let mid = &data[1..4];
    println!("  &data[1..4]      = {mid:?}");
    println!(
        "  windows(3)       = {:?}",
        data.windows(3).collect::<Vec<_>>()
    );
    println!(
        "  chunks(4)        = {:?}",
        data.chunks(4).collect::<Vec<_>>()
    );
    let (left, right) = data.split_at(2);
    println!("  split_at(2)      = {left:?} | {right:?}");
    let mut grid = vec![1, 2, 3, 4];
    let (a, b) = grid.split_at_mut(2);
    a[0] += b[1]; // two live &mut slices over disjoint halves
    println!("  split_at_mut: a[0] += b[1] -> {grid:?}");

    println!("\n== 6. sorting variants ==");
    let mut words = vec!["pear", "fig", "apple", "kiwi", "date"];
    words.sort();
    println!("  sort()                 {words:?}");
    words.sort_by_key(|w| w.len());
    println!("  sort_by_key(len)       {words:?}  (stable: ties keep order)");
    words.sort_by_key(|w| Reverse(w.len()));
    println!("  sort_by_key(Reverse)   {words:?}");
    let mut nums = vec![5, -3, 9, 0, -3, 2];
    nums.sort_unstable();
    println!("  sort_unstable()        {nums:?}");
    nums.sort_by(|a, b| b.cmp(a));
    println!("  descending via sort_by {nums:?}");
    let mut floats: Vec<f64> = vec![2.5, -1.0, 9.75, 0.0];
    floats.sort_by(|a, b| a.total_cmp(b));
    println!("  f64 via total_cmp      {floats:?}");
    let mut keyed = vec!["bb", "a", "ccc"];
    keyed.sort_by_cached_key(|s| s.to_uppercase()); // key computed once per item
    println!("  sort_by_cached_key     {keyed:?}");

    println!("\n== 7. dedup, retain, drain, rotate ==");
    let mut v = vec![1, 1, 2, 2, 2, 3, 1, 1];
    v.dedup();
    println!("  dedup (adjacent only)  {v:?}");
    let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
    v.retain(|x| x % 2 == 0);
    println!("  retain(even)           {v:?}");
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let drained: Vec<i32> = v.drain(1..3).collect();
    println!("  drain(1..3) -> {drained:?}, left {v:?}");
    v.rotate_left(1);
    println!("  rotate_left(1)         {v:?}");
    v.reverse();
    println!("  reverse()              {v:?}");
    let tail = v.split_off(2);
    println!("  split_off(2)           {v:?} + {tail:?}");

    println!("\n== 8. a 2-D grid: Vec<Vec<T>> versus one flat Vec ==");
    let (rows, cols) = (3usize, 4usize);
    let mut nested = vec![vec![0i32; cols]; rows];
    let mut flat = vec![0i32; rows * cols];
    for r in 0..rows {
        for c in 0..cols {
            nested[r][c] = (r * 10 + c) as i32;
            flat[r * cols + c] = (r * 10 + c) as i32;
        }
    }
    println!(
        "  nested[2][1] = {}, flat[2 * {cols} + 1] = {}",
        nested[2][1],
        flat[2 * cols + 1]
    );
    println!("  row 1 of flat as a slice: {:?}", &flat[cols..2 * cols]);
    let n = 3000usize;
    let big_nested = vec![vec![1u32; n]; n];
    let big_flat = vec![1u32; n * n];
    let t = Instant::now();
    let mut s1 = 0u64;
    for r in 0..n {
        for c in 0..n {
            s1 += big_nested[r][c] as u64;
        }
    }
    let t_row = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let mut s2 = 0u64;
    for c in 0..n {
        for r in 0..n {
            s2 += big_nested[r][c] as u64;
        }
    }
    let t_col = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let s3: u64 = big_flat.iter().map(|&x| x as u64).sum();
    let t_flat = t.elapsed().as_secs_f64() * 1000.0;
    println!("  {n}x{n} sums agree: {}", s1 == s2 && s2 == s3);
    println!(
        "  nested row-by-row {t_row:>6.1} ms | nested column-by-column {t_col:>6.1} ms | flat iter {t_flat:>6.1} ms"
    );

    println!("\n== 9. two pointers and a sliding window ==");
    let sorted = [1, 3, 4, 6, 8, 11];
    let (mut i, mut j) = (0usize, sorted.len() - 1);
    let target = 10;
    while i < j {
        let s = sorted[i] + sorted[j];
        if s == target {
            break;
        } else if s < target {
            i += 1;
        } else {
            j -= 1;
        }
    }
    println!("  two pointers on {sorted:?} for sum {target}: indices ({i}, {j})");
    let temps = [3, 1, 4, 1, 5, 9, 2, 6];
    let k = 3;
    let best = temps
        .windows(k)
        .map(|w| w.iter().sum::<i32>())
        .max()
        .unwrap();
    println!("  best sum of {k} consecutive in {temps:?} = {best}");
    let mut sum: i32 = temps[..k].iter().sum();
    let mut best2 = sum;
    for i in k..temps.len() {
        sum += temps[i] - temps[i - k]; // slide: add the new item, drop the old one
        best2 = best2.max(sum);
    }
    println!("  same with an O(1) slide update    = {best2}");
}
