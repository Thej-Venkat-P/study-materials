//! DSA lesson 39 — Game theory (reference solutions).
//!
//! The lesson is `08-dsa/39_game_theory.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_39` (from `09-rust/code`).

pub struct Solution;

/// The eight lines of noughts and crosses; bit 0 is the cell at the top left, bit 8 at the bottom right.
const LINES: [u16; 8] = [
    0b000_000_111,
    0b000_111_000,
    0b111_000_000,
    0b001_001_001,
    0b010_010_010,
    0b100_100_100,
    0b100_010_001,
    0b001_010_100,
];

/// The smallest number (from 0 on) that is not in the list: the "minimum excluded value".
pub fn mex(values: &[u32]) -> u32 {
    let mut seen = vec![false; values.len() + 1]; // the answer is at most the length of the list
    for &value in values {
        if let Some(slot) = seen.get_mut(value as usize) {
            *slot = true;
        }
    }
    seen.iter().take_while(|&&present| present).count() as u32
}

/// Grundy numbers of the heaps 0..=n, if a move takes a number of stones that is in `takes`.
pub fn grundy_numbers(n: usize, takes: &[usize]) -> Vec<u32> {
    let mut grundy: Vec<u32> = Vec::with_capacity(n + 1);
    for stones in 0..=n {
        let after: Vec<u32> = takes
            .iter()
            .filter(|&&take| 0 < take && take <= stones)
            .map(|&take| grundy[stones - take])
            .collect();
        grundy.push(mex(&after));
    }
    grundy
}

/// A winning move in Nim as (heap, its new size), or `None` if every move loses.
pub fn nim_move(heaps: &[u32]) -> Option<(usize, u32)> {
    let total = heaps.iter().fold(0, |xor, &heap| xor ^ heap);
    heaps
        .iter()
        .enumerate()
        .map(|(i, &heap)| (i, heap, heap ^ total))
        .find(|&(_, heap, target)| target < heap)
        .map(|(i, _, target)| (i, target))
}

/// Noughts and crosses with alpha–beta: +1, 0 or −1 for the side that moves now.
/// `me` and `other` are the cells of the two sides as bits; `nodes` counts the positions.
pub fn alpha_beta(me: u16, other: u16, mut low: i32, high: i32, nodes: &mut u64) -> i32 {
    *nodes += 1;
    if LINES.iter().any(|&line| line & !other == 0) {
        return -1; // the last move has won
    }
    let free = !(me | other) & 0b111_111_111;
    if free == 0 {
        return 0;
    }
    let mut best = i32::MIN;
    for cell in (0..9).filter(|&cell| free >> cell & 1 == 1) {
        // change sides: the other one moves next, and its gain is my loss
        let value = -alpha_beta(other, me | 1 << cell, -high, -low, nodes);
        best = best.max(value);
        low = low.max(best);
        if low >= high {
            break; // the other side will never allow this position
        }
    }
    best
}

impl Solution {
    /// LeetCode 486 — Predict the Winner: lead[i] = best lead of the player to move on the cards i..=j.
    pub fn predict_the_winner(nums: Vec<i32>) -> bool {
        let mut lead = nums.clone();
        for length in 2..=nums.len() {
            for i in 0..=nums.len() - length {
                let j = i + length - 1;
                lead[i] = (nums[i] - lead[i + 1]).max(nums[j] - lead[i]);
            }
        }
        lead[0] >= 0
    }

    /// LeetCode 464 — Can I Win: one answer per set of used numbers, O(2^n · n).
    pub fn can_i_win(max_choosable_integer: i32, desired_total: i32) -> bool {
        let n = max_choosable_integer;
        if desired_total <= 0 {
            return true;
        }
        if n * (n + 1) / 2 < desired_total {
            return false; // nobody can reach the total
        }
        let mut wins = vec![false; 1 << n];
        for used in (0..1usize << n).rev() {
            let sum: i32 = (0..n).filter(|&i| used >> i & 1 == 1).map(|i| i + 1).sum();
            wins[used] = sum < desired_total
                && (0..n)
                    .filter(|&i| used >> i & 1 == 0)
                    .any(|i| sum + i + 1 >= desired_total || !wins[used | 1 << i]);
        }
        wins[0]
    }

    /// LeetCode 1406 — Stone Game III: lead[i] = best lead of the player to move on the piles i.. .
    pub fn stone_game_iii(stone_value: Vec<i32>) -> String {
        let n = stone_value.len();
        let mut lead = vec![0; n + 1];
        for i in (0..n).rev() {
            let (mut taken, mut best) = (0, i32::MIN);
            for j in i..n.min(i + 3) {
                taken += stone_value[j];
                best = best.max(taken - lead[j + 1]);
            }
            lead[i] = best;
        }
        match lead[0] {
            0 => "Tie",
            1.. => "Alice",
            _ => "Bob",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny random generator, so that the tests need no crate.
    struct Lcg(u64);

    impl Lcg {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 33) as usize % n
        }
    }

    #[test]
    fn mex_examples() {
        assert_eq!(mex(&[]), 0);
        assert_eq!(mex(&[0, 1, 3]), 2);
        assert_eq!(mex(&[1, 2, 7]), 0);
        assert_eq!(mex(&[2, 0, 1, 1, 0]), 3);
    }

    #[test]
    fn grundy_numbers_of_subtraction_games() {
        let plain = grundy_numbers(40, &[1, 2, 3]);
        assert!(plain.iter().enumerate().all(|(n, &g)| g as usize == n % 4));
        assert_eq!(
            grundy_numbers(13, &[1, 3, 4]),
            [0, 1, 0, 1, 2, 3, 2, 0, 1, 0, 1, 2, 3, 2]
        );
        // a heap is lost exactly if its number is 0
        let mut wins = [false; 60];
        for n in 0..60 {
            wins[n] = [2, 5, 6].iter().any(|&take| take <= n && !wins[n - take]);
        }
        let grundy = grundy_numbers(59, &[2, 5, 6]);
        assert!((0..60).all(|n| wins[n] == (grundy[n] != 0)));
    }

    #[test]
    fn nim_move_matches_trying_all_games() {
        // wins[a][b][c]: can the player to move win with these three heaps?
        let mut wins = vec![vec![vec![false; 8]; 8]; 8];
        for a in 0..8usize {
            for b in 0..8usize {
                for c in 0..8usize {
                    wins[a][b][c] = (0..a).any(|x| !wins[x][b][c])
                        || (0..b).any(|x| !wins[a][x][c])
                        || (0..c).any(|x| !wins[a][b][x]);
                    let mut heaps = [a as u32, b as u32, c as u32];
                    let found = nim_move(&heaps);
                    assert_eq!(found.is_some(), wins[a][b][c]);
                    if let Some((i, target)) = found {
                        assert!(target < heaps[i]);
                        heaps[i] = target;
                        assert!(!wins[heaps[0] as usize][heaps[1] as usize][heaps[2] as usize]);
                    }
                }
            }
        }
    }

    fn minimax(me: u16, other: u16, nodes: &mut u64) -> i32 {
        *nodes += 1;
        if LINES.iter().any(|&line| line & !other == 0) {
            return -1;
        }
        (0..9)
            .filter(|&cell| (me | other) >> cell & 1 == 0)
            .map(|cell| -minimax(other, me | 1 << cell, nodes))
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn alpha_beta_equals_minimax() {
        let (mut all, mut few) = (0, 0);
        assert_eq!(minimax(0, 0, &mut all), 0);
        assert_eq!(alpha_beta(0, 0, -1, 1, &mut few), 0);
        assert_eq!(all, 549_946);
        assert!(few * 20 < all, "{few} positions");
        let mut rng = Lcg(4);
        for _ in 0..300 {
            // a random position that is not decided yet
            let (mut me, mut other) = (0u16, 0u16);
            for _ in 0..rng.below(7) {
                let cell = rng.below(9);
                if (me | other) >> cell & 1 == 0 && !LINES.iter().any(|&line| line & !other == 0) {
                    (me, other) = (other, me | 1 << cell);
                }
            }
            let fast = alpha_beta(me, other, -1, 1, &mut few);
            assert_eq!(fast, minimax(me, other, &mut all));
        }
    }

    #[test]
    fn predict_the_winner_matches_the_full_tree() {
        fn lead(cards: &[i32]) -> i32 {
            match cards {
                [] => 0,
                [first, rest @ ..] => {
                    let (last, front) = cards.split_last().unwrap();
                    (first - lead(rest)).max(last - lead(front))
                }
            }
        }
        assert!(!Solution::predict_the_winner(vec![1, 5, 2]));
        assert!(Solution::predict_the_winner(vec![1, 5, 233, 7]));
        let mut rng = Lcg(5);
        for _ in 0..200 {
            let cards: Vec<i32> = (0..1 + rng.below(9))
                .map(|_| rng.below(20) as i32)
                .collect();
            let slow = lead(&cards) >= 0;
            assert_eq!(Solution::predict_the_winner(cards), slow);
        }
    }

    #[test]
    fn can_i_win_matches_the_full_tree() {
        fn wins(free: &[i32], missing: i32) -> bool {
            missing > 0
                && free.iter().any(|&x| {
                    let rest: Vec<i32> = free.iter().copied().filter(|&y| y != x).collect();
                    !wins(&rest, missing - x) && (x >= missing || missing <= free.iter().sum())
                })
        }
        assert!(!Solution::can_i_win(10, 11));
        assert!(Solution::can_i_win(10, 0));
        assert!(Solution::can_i_win(10, 1));
        for n in 1..=6 {
            let free: Vec<i32> = (1..=n).collect();
            for total in 1..=n * (n + 1) / 2 + 2 {
                let slow = total <= n * (n + 1) / 2 && wins(&free, total);
                assert_eq!(Solution::can_i_win(n, total), slow, "{n} {total}");
            }
        }
    }

    #[test]
    fn stone_game_iii_matches_the_full_tree() {
        fn lead(piles: &[i32]) -> i32 {
            (1..=piles.len().min(3))
                .map(|k| piles[..k].iter().sum::<i32>() - lead(&piles[k..]))
                .max()
                .unwrap_or(0)
        }
        for (piles, winner) in [
            (vec![1, 2, 3, 7], "Bob"),
            (vec![1, 2, 3, -9], "Alice"),
            (vec![1, 2, 3, 6], "Tie"),
        ] {
            assert_eq!(Solution::stone_game_iii(piles), winner);
        }
        let mut rng = Lcg(6);
        for _ in 0..200 {
            let piles: Vec<i32> = (0..1 + rng.below(10))
                .map(|_| rng.below(19) as i32 - 9)
                .collect();
            let slow = ["Bob", "Tie", "Alice"][(lead(&piles).signum() + 1) as usize];
            assert_eq!(Solution::stone_game_iii(piles), slow);
        }
    }
}
