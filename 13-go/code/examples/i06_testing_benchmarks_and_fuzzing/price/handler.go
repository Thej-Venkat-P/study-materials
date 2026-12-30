package price

import (
	"fmt"
	"net/http"
)

// Handler answers GET /cents?price=12.50 with the number of cents.
func Handler() http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		cents, err := Parse(r.URL.Query().Get("price"))
		if err != nil {
			http.Error(w, "bad price", http.StatusBadRequest)
			return
		}
		fmt.Fprintln(w, cents)
	})
}
