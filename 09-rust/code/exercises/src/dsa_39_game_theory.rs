//! DSA lesson 39 — Game theory (exercises).
//!
//! The lesson is `08-dsa/39_game_theory.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_39` (from `09-rust/code`).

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
    todo!(
        "mark the values that are there (larger ones than the length don't matter), then count how many are present from 0 on without a gap"
    )
}

/// Grundy numbers of the heaps 0..=n, if a move takes a number of stones that is in `takes`.
pub fn grundy_numbers(n: usize, takes: &[usize]) -> Vec<u32> {
    todo!(
        "from small heaps to large ones: collect the Grundy numbers after every possible move, then take the mex"
    )
}

/// A winning move in Nim as (heap, its new size), or `None` if every move loses.
pub fn nim_move(heaps: &[u32]) -> Option<(usize, u32)> {
    todo!("XOR of all heaps; find a heap that gets smaller when you XOR it with the total")
}

/// Noughts and crosses with alpha–beta: +1, 0 or −1 for the side that moves now.
/// `me` and `other` are the cells of the two sides as bits; `nodes` counts the positions.
pub fn alpha_beta(me: u16, other: u16, mut low: i32, high: i32, nodes: &mut u64) -> i32 {
    todo!(
        "the last move belongs to `other`: if it completed a line, return -1; no free cell: 0; else try each free cell with the sides swapped and the window turned round: -alpha_beta(other, me | bit, -high, -low, nodes)"
    )
}

impl Solution {
    /// LeetCode 486 — Predict the Winner: lead[i] = best lead of the player to move on the cards i..=j.
    pub fn predict_the_winner(nums: Vec<i32>) -> bool {
        todo!(
            "the lead of the player to move: take the left card minus the lead on the rest, or the right card minus the lead on the rest; one row is enough"
        )
    }

    /// LeetCode 464 — Can I Win: one answer per set of used numbers, O(2^n · n).
    pub fn can_i_win(max_choosable_integer: i32, desired_total: i32) -> bool {
        todo!(
            "wins[used] for every set of used numbers, from the full set down to the empty one; check first whether the total can be reached at all"
        )
    }

    /// LeetCode 1406 — Stone Game III: lead[i] = best lead of the player to move on the piles i.. .
    pub fn stone_game_iii(stone_value: Vec<i32>) -> String {
        todo!(
            "from right to left: the best of 'take 1, 2 or 3 piles, minus the lead of the other player on the rest'"
        )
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
