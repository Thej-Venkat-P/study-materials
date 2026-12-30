// Package d12 holds the reference solutions for "Choosing the right structure".
package d12

import (
	"cmp"
	"container/heap"
	"maps"
	"slices"
	"strings"
)

// topKFrequent returns the k most frequent numbers in any order. (LeetCode 347) 10 minutes
func topKFrequent(nums []int, k int) []int {
	count := map[int]int{}
	for _, v := range nums {
		count[v]++
	}
	byCount := slices.SortedFunc(maps.Keys(count), func(a, b int) int {
		return cmp.Compare(count[b], count[a])
	})
	return byCount[:k]
}

// lengthOfLIS returns the length of the longest strictly rising subsequence. (LeetCode 300)
// 15 minutes
func lengthOfLIS(nums []int) int {
	var tails []int // tails[i]: the smallest last value of a rising subsequence of length i+1
	for _, v := range nums {
		i, _ := slices.BinarySearch(tails, v)
		if i == len(tails) {
			tails = append(tails, v)
		} else {
			tails[i] = v
		}
	}
	return len(tails)
}

// suggestedProducts returns up to three products after each typed letter of searchWord:
// the first ones in alphabetical order that start with the letters so far. (LeetCode 1268)
// 15 minutes
func suggestedProducts(products []string, searchWord string) [][]string {
	sorted := slices.Sorted(slices.Values(products))
	out := make([][]string, len(searchWord))
	for i := range searchWord {
		prefix := searchWord[:i+1]
		first, _ := slices.BinarySearch(sorted, prefix) // words with this prefix start here
		sorted = sorted[first:]
		for _, p := range sorted[:min(3, len(sorted))] {
			if strings.HasPrefix(p, prefix) {
				out[i] = append(out[i], p)
			}
		}
	}
	return out
}

// accountsMerge merges accounts that share an address. An account is a name followed by
// addresses. The addresses of each result are sorted. (LeetCode 721) 25 minutes
func accountsMerge(accounts [][]string) [][]string {
	parent := make([]int, len(accounts))
	for i := range parent {
		parent[i] = i
	}
	find := func(x int) int {
		for parent[x] != x {
			parent[x] = parent[parent[x]]
			x = parent[x]
		}
		return x
	}
	owner := map[string]int{} // address to the first account that has it
	for i, account := range accounts {
		for _, address := range account[1:] {
			if first, ok := owner[address]; ok {
				parent[find(i)] = find(first)
			} else {
				owner[address] = i
			}
		}
	}
	addresses := map[int][]string{} // root account to all addresses of the group
	for address, i := range owner {
		addresses[find(i)] = append(addresses[find(i)], address)
	}
	var out [][]string
	for root, list := range addresses {
		slices.Sort(list)
		out = append(out, append([]string{accounts[root][0]}, list...))
	}
	return out
}

type tweet struct{ time, id int }

// Twitter is a tiny news feed. (LeetCode 355) 25 minutes
type Twitter struct {
	time    int
	tweets  map[int][]tweet // user to messages, oldest first
	follows map[int]map[int]bool
}

// Constructor returns an empty feed.
func Constructor() Twitter {
	return Twitter{tweets: map[int][]tweet{}, follows: map[int]map[int]bool{}}
}

// PostTweet stores a new message.
func (t *Twitter) PostTweet(userId int, tweetId int) {
	t.time++
	t.tweets[userId] = append(t.tweets[userId], tweet{t.time, tweetId})
}

// newest is a heap of message lists. The list with the newest last message is on top.
type newest [][]tweet

func (h newest) Len() int           { return len(h) }
func (h newest) Less(i, j int) bool { return h[i][len(h[i])-1].time > h[j][len(h[j])-1].time }
func (h newest) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *newest) Push(x any)        { *h = append(*h, x.([]tweet)) }
func (h *newest) Pop() any {
	old := *h
	last := old[len(old)-1]
	*h = old[:len(old)-1]
	return last
}

// GetNewsFeed returns the 10 newest messages of the user and of everybody they follow, newest first.
func (t *Twitter) GetNewsFeed(userId int) []int {
	h := &newest{}
	if own := t.tweets[userId]; len(own) > 0 {
		*h = append(*h, own)
	}
	for other := range t.follows[userId] {
		if list := t.tweets[other]; len(list) > 0 && other != userId {
			*h = append(*h, list)
		}
	}
	heap.Init(h)
	var feed []int
	for h.Len() > 0 && len(feed) < 10 {
		list := (*h)[0]
		feed = append(feed, list[len(list)-1].id)
		if len(list) == 1 {
			heap.Pop(h)
		} else {
			(*h)[0] = list[:len(list)-1] // the next older message of the same user
			heap.Fix(h, 0)
		}
	}
	return feed
}

// Follow lets follower see the messages of followee.
func (t *Twitter) Follow(followerId int, followeeId int) {
	if t.follows[followerId] == nil {
		t.follows[followerId] = map[int]bool{}
	}
	t.follows[followerId][followeeId] = true
}

// Unfollow ends that.
func (t *Twitter) Unfollow(followerId int, followeeId int) {
	delete(t.follows[followerId], followeeId)
}

// numBusesToDestination returns the smallest number of buses from source to target, or -1.
// routes[i] holds the stops of bus i, which drives around in a circle. (LeetCode 815) 30 minutes
func numBusesToDestination(routes [][]int, source int, target int) int {
	if source == target {
		return 0
	}
	busesAt := map[int][]int{} // stop to the buses that stop there
	for bus, stops := range routes {
		for _, stop := range stops {
			busesAt[stop] = append(busesAt[stop], bus)
		}
	}
	taken := make([]int, len(routes)) // how many buses we have used when we sit in this one
	var queue []int                   // of buses, not of stops
	for _, bus := range busesAt[source] {
		taken[bus] = 1
		queue = append(queue, bus)
	}
	for len(queue) > 0 {
		bus := queue[0]
		queue = queue[1:]
		for _, stop := range routes[bus] {
			if stop == target {
				return taken[bus]
			}
			for _, next := range busesAt[stop] {
				if taken[next] == 0 {
					taken[next] = taken[bus] + 1
					queue = append(queue, next)
				}
			}
			delete(busesAt, stop) // every stop has to be looked at only once
		}
	}
	return -1
}
