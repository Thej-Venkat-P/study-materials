package price

import (
	"testing"
	"testing/synctest"
	"time"
)

func TestCacheForgets(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		c := NewCache(time.Hour)
		c.Set("tea", 450)

		time.Sleep(59 * time.Minute)
		if _, ok := c.Get("tea"); !ok {
			t.Error("forgotten after 59 minutes, want one hour")
		}
		time.Sleep(2 * time.Minute)
		if got, ok := c.Get("tea"); ok {
			t.Errorf("still %d after 61 minutes", got)
		}
	})
}
