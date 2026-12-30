// Package dsa19 holds the Go templates of the DSA lesson "Greedy algorithms".
//
// Lesson: 08-dsa/19_greedy_algorithms.ipynb, section "In Go". Run: go test ./solutions/dsa_19...
package dsa19

import (
	"maps"
	"slices"
)

// LeetCode 55, Jump Game: remember only the farthest index that you can reach.
func canJump(nums []int) bool {
	reach := 0
	for i, x := range nums {
		if i > reach {
			return false // nothing before i gets here
		}
		reach = max(reach, i+x)
	}
	return true
}

// LeetCode 45, Jump Game II: the levels of a breadth-first search, without a queue.
func jump(nums []int) int {
	jumps, levelEnd, farthest := 0, 0, 0
	for i := range len(nums) - 1 {
		farthest = max(farthest, i+nums[i])
		if i == levelEnd {
			jumps++ // everything beyond this index needs one more jump
			levelEnd = farthest
		}
	}
	return jumps
}

// LeetCode 134, Gas Station: start again after the station where the tank went below zero.
func canCompleteCircuit(gas []int, cost []int) int {
	total, tank, start := 0, 0, 0
	for i := range gas {
		total += gas[i] - cost[i]
		tank += gas[i] - cost[i]
		if tank < 0 {
			start, tank = i+1, 0 // no station up to i can be the start
		}
	}
	if total < 0 {
		return -1
	}
	return start
}

// LeetCode 763, Partition Labels: a part ends where the last copy of all its letters is.
func partitionLabels(s string) []int {
	var last [26]int
	for i := range len(s) {
		last[s[i]-'a'] = i
	}
	var parts []int
	start, end := 0, 0
	for i := range len(s) {
		end = max(end, last[s[i]-'a'])
		if i == end {
			parts = append(parts, end-start+1)
			start = i + 1
		}
	}
	return parts
}

// LeetCode 846, Hand of Straights: the smallest card that is left must start a group.
func isNStraightHand(hand []int, groupSize int) bool {
	if len(hand)%groupSize != 0 {
		return false
	}
	counts := map[int]int{}
	for _, card := range hand {
		counts[card]++
	}
	for _, first := range slices.Sorted(maps.Keys(counts)) { // a map has no order of its own
		k := counts[first] // k copies are left, so k groups start here
		if k == 0 {
			continue
		}
		for card := first; card < first+groupSize; card++ {
			if counts[card] < k {
				return false
			}
			counts[card] -= k
		}
	}
	return true
}
