package dsa16

import (
	"math"
	"math/rand/v2"
	"testing"
)

func TestNetworkDelayTime(t *testing.T) {
	tests := []struct {
		times      [][]int
		n, k, want int
	}{
		{[][]int{{2, 1, 1}, {2, 3, 1}, {3, 4, 1}}, 4, 2, 2},
		{[][]int{{1, 2, 1}}, 2, 1, 1},
		{[][]int{{1, 2, 1}}, 2, 2, -1},
		{[][]int{{1, 2, 10}, {1, 3, 1}, {3, 2, 2}}, 3, 1, 3}, // the detour is faster
		{nil, 1, 1, 0},
	}
	for _, tc := range tests {
		if got := networkDelayTime(tc.times, tc.n, tc.k); got != tc.want {
			t.Errorf("networkDelayTime(%v, %d, %d) = %d, want %d", tc.times, tc.n, tc.k, got, tc.want)
		}
	}
}

func TestFindCheapestPrice(t *testing.T) {
	four := [][]int{{0, 1, 100}, {1, 2, 100}, {2, 0, 100}, {1, 3, 600}, {2, 3, 200}}
	three := [][]int{{0, 1, 100}, {1, 2, 100}, {0, 2, 500}}
	tests := []struct {
		n                 int
		flights           [][]int
		src, dst, k, want int
	}{
		{4, four, 0, 3, 1, 700},
		{3, three, 0, 2, 1, 200},
		{3, three, 0, 2, 0, 500},
		{2, nil, 0, 1, 1, -1},
	}
	for _, tc := range tests {
		if got := findCheapestPrice(tc.n, tc.flights, tc.src, tc.dst, tc.k); got != tc.want {
			t.Errorf("findCheapestPrice(%d, %v, %d, %d, %d) = %d, want %d",
				tc.n, tc.flights, tc.src, tc.dst, tc.k, got, tc.want)
		}
	}
}

func TestMinimumObstacles(t *testing.T) {
	tests := []struct {
		grid [][]int
		want int
	}{
		{[][]int{{0, 1, 1}, {1, 1, 0}, {1, 1, 0}}, 2},
		{[][]int{{0, 1, 0, 0, 0}, {0, 1, 0, 1, 0}, {0, 0, 0, 1, 0}}, 0},
		{[][]int{{0}}, 0},
	}
	for _, tc := range tests {
		if got := minimumObstacles(tc.grid); got != tc.want {
			t.Errorf("minimumObstacles(%v) = %d, want %d", tc.grid, got, tc.want)
		}
	}
}

func TestMinCostConnectPoints(t *testing.T) {
	tests := []struct {
		points [][]int
		want   int
	}{
		{[][]int{{0, 0}, {2, 2}, {3, 10}, {5, 2}, {7, 0}}, 20},
		{[][]int{{3, 12}, {-2, 5}, {-4, 1}}, 18},
		{[][]int{{0, 0}}, 0},
		{[][]int{{1, 1}, {1, 1}}, 0},
	}
	for _, tc := range tests {
		if got := minCostConnectPoints(tc.points); got != tc.want {
			t.Errorf("minCostConnectPoints(%v) = %d, want %d", tc.points, got, tc.want)
		}
	}
}

func TestSwimInWater(t *testing.T) {
	spiral := [][]int{{0, 1, 2, 3, 4}, {24, 23, 22, 21, 5}, {12, 13, 14, 15, 16}, {11, 17, 18, 19, 20}, {10, 9, 8, 7, 6}}
	tests := []struct {
		grid [][]int
		want int
	}{
		{[][]int{{0, 2}, {1, 3}}, 3},
		{spiral, 16},
		{[][]int{{0}}, 0},
	}
	for _, tc := range tests {
		if got := swimInWater(tc.grid); got != tc.want {
			t.Errorf("swimInWater(%v) = %d, want %d", tc.grid, got, tc.want)
		}
	}
}

// The simple version relaxes every edge n times (Bellman-Ford).
func TestNetworkDelayTimeRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 1000 {
		n := 1 + rng.IntN(6)
		var times [][]int
		for range rng.IntN(12) {
			times = append(times, []int{1 + rng.IntN(n), 1 + rng.IntN(n), rng.IntN(10)})
		}
		k := 1 + rng.IntN(n)
		dist := make([]int, n+1)
		for i := range dist {
			dist[i] = math.MaxInt32
		}
		dist[k] = 0
		for range n {
			for _, e := range times {
				dist[e[1]] = min(dist[e[1]], dist[e[0]]+e[2])
			}
		}
		want := 0
		for _, d := range dist[1:] {
			want = max(want, d)
		}
		if want >= math.MaxInt32 {
			want = -1
		}
		if got := networkDelayTime(times, n, k); got != want {
			t.Fatalf("networkDelayTime(%v, %d, %d) = %d, want %d", times, n, k, got, want)
		}
	}
}
