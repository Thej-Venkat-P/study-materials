package b06

import (
	"slices"
	"testing"
)

func TestRect(t *testing.T) {
	r := Rect{W: 3, H: 4}
	if got := r.Area(); got != 12 {
		t.Errorf("%+v.Area() = %v, want 12", r, got)
	}
	r.Scale(2)
	if want := (Rect{W: 6, H: 8}); r != want {
		t.Errorf("after Scale(2): %+v, want %+v", r, want)
	}
}

func TestRaise(t *testing.T) {
	team := []Employee{{"Ada", 4000}, {"Bob", 3500}}
	Raise(team, 250)
	want := []Employee{{"Ada", 4250}, {"Bob", 3750}}
	if !slices.Equal(team, want) {
		t.Errorf("after Raise(team, 250): %+v, want %+v", team, want)
	}
}

func TestApply(t *testing.T) {
	before := Profile{Name: "Ada", Age: 36}
	tests := []struct {
		name  string
		patch Patch
		want  Profile
	}{
		{"no change", Patch{}, Profile{"Ada", 36}},
		{"new name", Patch{Name: new("Grace")}, Profile{"Grace", 36}},
		{"age zero is a value", Patch{Age: new(0)}, Profile{"Ada", 0}},
		{"both", Patch{Name: new(""), Age: new(40)}, Profile{"", 40}},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			p := before
			if got := Apply(p, tc.patch); got != tc.want {
				t.Errorf("got %+v, want %+v", got, tc.want)
			}
		})
	}
}

func TestInventory(t *testing.T) {
	inv := NewInventory()
	inv.Add("tea", 3)
	inv.Add("tea", 2)
	if got := inv.Count("tea"); got != 5 {
		t.Errorf("Count(tea) = %d, want 5", got)
	}
	if got := inv.Count("milk"); got != 0 {
		t.Errorf("Count(milk) = %d, want 0", got)
	}
	other := inv.Clone()
	if got := other.Count("tea"); got != 5 {
		t.Errorf("the clone has %d tea, want 5", got)
	}
	other.Add("tea", 100)
	if got := inv.Count("tea"); got != 5 {
		t.Errorf("a change to the clone changed the original: Count(tea) = %d, want 5", got)
	}
}

func list(values ...int) *Node {
	var head *Node
	for _, v := range slices.Backward(values) {
		head = &Node{Val: v, Next: head}
	}
	return head
}

func values(n *Node) []int {
	var out []int
	for ; n != nil && len(out) < 100; n = n.Next {
		out = append(out, n.Val)
	}
	return out
}

func TestList(t *testing.T) {
	for _, vals := range [][]int{nil, {1}, {1, 2}, {1, 2, 3, 4}} {
		head := list(vals...)
		if got := head.Len(); got != len(vals) {
			t.Errorf("list %v: Len() = %d, want %d", vals, got, len(vals))
		}
		want := slices.Clone(vals)
		slices.Reverse(want)
		if got := values(Reverse(head)); !slices.Equal(got, want) {
			t.Errorf("Reverse(%v) = %v, want %v", vals, got, want)
		}
	}
}

func TestReverseReusesNodes(t *testing.T) {
	head := list(1, 2, 3)
	last := head.Next.Next
	if got := Reverse(head); got != last {
		t.Errorf("the first node after Reverse has value %d, want the old last node (value 3)", got.Val)
	}
}

func TestCountingStore(t *testing.T) {
	var c CountingStore
	c.Put("a", "1")
	c.PutAll(map[string]string{"b": "2", "c": "3"})
	if c.Len() != 3 {
		t.Errorf("Len() = %d, want 3", c.Len())
	}
	if c.Writes != 3 {
		t.Errorf("Writes = %d after one Put and a PutAll with two values, want 3", c.Writes)
	}
}
