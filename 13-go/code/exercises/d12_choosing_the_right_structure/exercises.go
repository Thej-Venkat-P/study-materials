// Package d12 holds the exercises for "Choosing the right structure".
// Replace the lines marked TODO with your solution, then run
//
//	go test ./exercises/d12...
//
// All functions have the signatures of LeetCode. Take the time that is given with each of them.
package d12

// topKFrequent returns the k most frequent numbers in any order. (LeetCode 347) 10 minutes
func topKFrequent(nums []int, k int) []int {
	return nil // TODO: exercise 1
}

// lengthOfLIS returns the length of the longest strictly rising subsequence. (LeetCode 300)
// 15 minutes
func lengthOfLIS(nums []int) int {
	return 0 // TODO: exercise 2
}

// suggestedProducts returns up to three products after each typed letter of searchWord:
// the first ones in alphabetical order that start with the letters so far. (LeetCode 1268)
// 15 minutes
func suggestedProducts(products []string, searchWord string) [][]string {
	return nil // TODO: exercise 3
}

// accountsMerge merges accounts that share an address. An account is a name followed by
// addresses. The addresses of each result are sorted. (LeetCode 721) 25 minutes
func accountsMerge(accounts [][]string) [][]string {
	return nil // TODO: exercise 4
}

// Twitter is a tiny news feed. (LeetCode 355) 25 minutes
type Twitter struct {
	// TODO: exercise 5, add the fields that you need
}

// Constructor returns an empty feed.
func Constructor() Twitter {
	return Twitter{} // TODO: exercise 5
}

// PostTweet stores a new message.
func (t *Twitter) PostTweet(userId int, tweetId int) {
	// TODO: exercise 5
}

// GetNewsFeed returns the 10 newest messages of the user and of everybody they follow, newest first.
func (t *Twitter) GetNewsFeed(userId int) []int {
	return nil // TODO: exercise 5
}

// Follow lets follower see the messages of followee.
func (t *Twitter) Follow(followerId int, followeeId int) {
	// TODO: exercise 5
}

// Unfollow ends that.
func (t *Twitter) Unfollow(followerId int, followeeId int) {
	// TODO: exercise 5
}

// numBusesToDestination returns the smallest number of buses from source to target, or -1.
// routes[i] holds the stops of bus i, which drives around in a circle. (LeetCode 815) 30 minutes
func numBusesToDestination(routes [][]int, source int, target int) int {
	return 0 // TODO: exercise 6
}
