# LeetCode problem tracker

updated: 2026-11-10 · Problems are grouped by the lesson that teaches their pattern, easy → hard. Tick a box when you've solved a problem **without** looking at a solution. (If you'd rather keep your progress out of git, copy this file to `problems.private.md` — files with `.private.` in the name are never committed.)

Columns: **NC150** = in the NeetCode 150 list, **B75** = in the Blind 75 list (✓ only where verified). Difficulty is LeetCode's own label, checked through its API.

Lessons are being added one at a time; each new lesson adds its section here.

## 05 · Sliding window — [lesson](05_sliding_window.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 |
|---|---|---|---|---|---|---|
| [ ] | 643 | [Maximum Average Subarray I](https://leetcode.com/problems/maximum-average-subarray-i/) | Easy | fixed window | | |
| [ ] | 121 | [Best Time to Buy and Sell Stock](https://leetcode.com/problems/best-time-to-buy-and-sell-stock/) | Easy | running minimum | ✓ | ✓ |
| [ ] | 219 | [Contains Duplicate II](https://leetcode.com/problems/contains-duplicate-ii/) | Easy | fixed window + set | | |
| [ ] | 1456 | [Maximum Number of Vowels in a Substring of Given Length](https://leetcode.com/problems/maximum-number-of-vowels-in-a-substring-of-given-length/) | Medium | fixed window + count | | |
| [ ] | 3 | [Longest Substring Without Repeating Characters](https://leetcode.com/problems/longest-substring-without-repeating-characters/) | Medium | variable window + set | ✓ | ✓ |
| [ ] | 1004 | [Max Consecutive Ones III](https://leetcode.com/problems/max-consecutive-ones-iii/) | Medium | variable window | | |
| [ ] | 1493 | [Longest Subarray of 1's After Deleting One Element](https://leetcode.com/problems/longest-subarray-of-1s-after-deleting-one-element/) | Medium | variable window | | |
| [ ] | 904 | [Fruit Into Baskets](https://leetcode.com/problems/fruit-into-baskets/) | Medium | at most k distinct | | |
| [ ] | 424 | [Longest Repeating Character Replacement](https://leetcode.com/problems/longest-repeating-character-replacement/) | Medium | variable window + count | ✓ | ✓ |
| [ ] | 209 | [Minimum Size Subarray Sum](https://leetcode.com/problems/minimum-size-subarray-sum/) | Medium | shortest valid window | | |
| [ ] | 567 | [Permutation in String](https://leetcode.com/problems/permutation-in-string/) | Medium | fixed window + count | ✓ | |
| [ ] | 438 | [Find All Anagrams in a String](https://leetcode.com/problems/find-all-anagrams-in-a-string/) | Medium | fixed window + count | | |
| [ ] | 76 | [Minimum Window Substring](https://leetcode.com/problems/minimum-window-substring/) | Hard | shortest valid window + count | ✓ | ✓ |
| [ ] | 239 | [Sliding Window Maximum](https://leetcode.com/problems/sliding-window-maximum/) | Hard | monotonic deque | ✓ | |
| [ ] | 480 | [Sliding Window Median](https://leetcode.com/problems/sliding-window-median/) | Hard | two heaps / SortedList | | |

**Not a sliding window (for contrast):** [Subarray Sum Equals K](https://leetcode.com/problems/subarray-sum-equals-k/) (Medium) — negative numbers break the window; use prefix sums + a hash map.
