package price

import "time"

// Cache remembers prices for a limited time.
type Cache struct {
	ttl     time.Duration
	entries map[string]entry
}

type entry struct {
	cents  int
	stored time.Time
}

// NewCache returns a cache that forgets every price after ttl.
func NewCache(ttl time.Duration) *Cache {
	return &Cache{ttl: ttl, entries: map[string]entry{}}
}

// Set stores a price.
func (c *Cache) Set(name string, cents int) {
	c.entries[name] = entry{cents, time.Now()}
}

// Get returns a price that isn't older than ttl.
func (c *Cache) Get(name string) (int, bool) {
	e, ok := c.entries[name]
	if !ok || time.Since(e.stored) > c.ttl {
		return 0, false
	}
	return e.cents, true
}
