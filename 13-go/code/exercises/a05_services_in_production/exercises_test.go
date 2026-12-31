package a05

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"testing/synctest"
	"time"
)

func TestReadSecret(t *testing.T) {
	path := filepath.Join(t.TempDir(), "key")
	if err := os.WriteFile(path, []byte("from-file\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	tests := []struct {
		name string
		env  map[string]string
		want string // "" means: an error
	}{
		{"variable", map[string]string{"API_KEY": "from-env"}, "from-env"},
		{"file", map[string]string{"API_KEY_FILE": path}, "from-file"},
		{"none", map[string]string{}, ""},
		{"both", map[string]string{"API_KEY": "from-env", "API_KEY_FILE": path}, ""},
		{"no such file", map[string]string{"API_KEY_FILE": path + "x"}, ""},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got, err := ReadSecret(func(name string) string { return tc.env[name] }, "API_KEY")
			if tc.want != "" && (got != tc.want || err != nil) {
				t.Errorf("got %q, %v, want %q", got, err, tc.want)
			}
			if tc.want == "" {
				if err == nil {
					t.Fatalf("got %q and no error", got)
				}
				if msg := err.Error(); !strings.Contains(msg, "API_KEY") || strings.Contains(msg, "from-") {
					t.Errorf("the message %q must say API_KEY and must not show the secret", msg)
				}
			}
		})
	}
}

func TestSecret(t *testing.T) {
	cfg := struct {
		Addr string
		Key  Secret
	}{":8080", "hunter2"}
	var logText strings.Builder
	slog.New(slog.NewJSONHandler(&logText, nil)).Info("start", "cfg", cfg, "key", cfg.Key)
	slog.New(slog.NewTextHandler(&logText, nil)).Info("start", "cfg", cfg, "key", cfg.Key)
	asJSON, err := json.Marshal(cfg)
	if err != nil {
		t.Fatal(err)
	}
	for how, text := range map[string]string{
		"%v":   fmt.Sprintf("%v", cfg),
		"%+v":  fmt.Sprintf("%+v", cfg),
		"%#v":  fmt.Sprintf("%#v", cfg),
		"JSON": string(asJSON),
		"slog": logText.String(),
	} {
		if strings.Contains(text, "hunter2") {
			t.Errorf("%s shows the secret: %s", how, text)
		}
		if !strings.Contains(text, "[hidden]") {
			t.Errorf("%s should say [hidden]: %s", how, text)
		}
	}
	if string(cfg.Key) != "hunter2" {
		t.Errorf("the value is lost: %q", string(cfg.Key))
	}
}

// answer makes a response without a network.
func answer(status int, header ...string) *http.Response {
	h := http.Header{}
	for i := 0; i+1 < len(header); i += 2 {
		h.Set(header[i], header[i+1])
	}
	return &http.Response{StatusCode: status, Header: h, Body: io.NopCloser(strings.NewReader(""))}
}

func TestForwardID(t *testing.T) {
	tests := []struct {
		name, inContext, inHeader, want string
	}{
		{"from the context", "shop-41", "", "shop-41"},
		{"no ID", "", "", ""},
		{"the header is set already", "shop-41", "other-7", "other-7"},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			sent := "nothing was sent"
			client := &http.Client{Transport: ForwardID(RoundTripFunc(func(r *http.Request) (*http.Response, error) {
				sent = r.Header.Get("X-Request-ID")
				return answer(200), nil
			}))}
			ctx := t.Context()
			if tc.inContext != "" {
				ctx = WithID(ctx, tc.inContext)
			}
			req, err := http.NewRequestWithContext(ctx, "GET", "http://stock.internal/tea", nil)
			if err != nil {
				t.Fatal(err)
			}
			if tc.inHeader != "" {
				req.Header.Set("X-Request-ID", tc.inHeader)
			}
			res, err := client.Do(req)
			if err != nil {
				t.Fatal(err)
			}
			res.Body.Close()
			if sent != tc.want {
				t.Errorf("X-Request-ID = %q, want %q", sent, tc.want)
			}
			if got := req.Header.Get("X-Request-ID"); got != tc.inHeader {
				t.Errorf("the request of the caller was changed: X-Request-ID is now %q", got)
			}
		})
	}
}

func TestCheckAll(t *testing.T) {
	broken := errors.New("connection refused")
	after := func(d time.Duration, err error) func(context.Context) error {
		return func(ctx context.Context) error {
			time.Sleep(d) // doesn't look at ctx
			return err
		}
	}
	synctest.Test(t, func(t *testing.T) {
		start := time.Now()
		got := CheckAll(t.Context(), 5*time.Second, map[string]func(context.Context) error{
			"database": after(2*time.Second, nil),
			"cache":    after(2*time.Second, broken),
			"queue":    after(time.Second, nil),
		})
		if len(got) != 1 || !errors.Is(got["cache"], broken) {
			t.Errorf("got %v, want only cache: %v", got, broken)
		}
		if took := time.Since(start); took != 2*time.Second {
			t.Errorf("took %v, want 2s, the time of the slowest check", took)
		}
	})
	synctest.Test(t, func(t *testing.T) {
		start := time.Now()
		got := CheckAll(t.Context(), 5*time.Second, map[string]func(context.Context) error{
			"database": after(time.Second, nil),
			"stuck":    after(time.Hour, nil),
		})
		if len(got) != 1 || !errors.Is(got["stuck"], context.DeadlineExceeded) {
			t.Errorf("got %v, want only stuck: %v", got, context.DeadlineExceeded)
		}
		if took := time.Since(start); took != 5*time.Second {
			t.Errorf("took %v, want 5s, the limit", took)
		}
		time.Sleep(time.Hour) // the stuck check ends, and nobody waits for its answer
	})
}

func TestHistogram(t *testing.T) {
	h := NewHistogram(0.1, 0.5, 2)
	for _, v := range []float64{0.05, 0.1, 0.25, 0.5, 1, 4} {
		h.Observe(v)
	}
	want := `# TYPE wait_seconds histogram
wait_seconds_bucket{le="0.1"} 2
wait_seconds_bucket{le="0.5"} 4
wait_seconds_bucket{le="2"} 5
wait_seconds_bucket{le="+Inf"} 6
wait_seconds_sum 5.9
wait_seconds_count 6
`
	if got := h.Text("wait_seconds"); got != want {
		t.Errorf("got\n%s\nwant\n%s", got, want)
	}

	busy := NewHistogram(1)
	var wg sync.WaitGroup
	for range 8 {
		wg.Go(func() {
			for range 500 {
				busy.Observe(0.5)
			}
		})
	}
	wg.Wait()
	if got := busy.Text("x"); !strings.Contains(got, "x_count 4000\n") {
		t.Errorf("4000 values from 8 goroutines give\n%s", got)
	}
}

// script answers one request after the other and remembers when they came.
type script struct {
	t       *testing.T
	start   time.Time
	replies []any // *http.Response or error
	times   []time.Duration
	open    int
}

type body struct{ s *script }

func (body) Read([]byte) (int, error) { return 0, io.EOF }
func (b body) Close() error           { b.s.open--; return nil }

func (s *script) RoundTrip(r *http.Request) (*http.Response, error) {
	n := len(s.times)
	s.times = append(s.times, time.Since(s.start))
	if n >= len(s.replies) {
		s.t.Fatalf("request number %d, expected only %d", n+1, len(s.replies))
	}
	if err, ok := s.replies[n].(error); ok {
		return nil, err
	}
	res := s.replies[n].(*http.Response)
	res.Body = body{s}
	s.open++
	return res, nil
}

func TestRetry(t *testing.T) {
	reset := errors.New("connection reset")
	tests := []struct {
		name    string
		method  string
		replies []any
		status  int   // of the final answer, 0 if there's an error
		err     error // the final error
		times   string
	}{
		{"good at once", "GET", []any{answer(200)}, 200, nil, "[0s]"},
		{"third time lucky", "GET", []any{answer(503), reset, answer(200)}, 200, nil, "[0s 1s 3s]"},
		{"never good", "GET", []any{answer(502), answer(504), answer(503)}, 503, nil, "[0s 1s 3s]"},
		{"ends with an error", "HEAD", []any{reset, answer(503), reset}, 0, reset, "[0s 1s 3s]"},
		{"our own mistake", "GET", []any{answer(404)}, 404, nil, "[0s]"},
		{"a bug over there", "GET", []any{answer(500)}, 500, nil, "[0s]"},
		{"not safe to repeat", "POST", []any{answer(503)}, 503, nil, "[0s]"},
		{"the server says when", "GET", []any{answer(429, "Retry-After", "7"), answer(200)}, 200, nil, "[0s 7s]"},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			synctest.Test(t, func(t *testing.T) {
				s := &script{t: t, start: time.Now(), replies: tc.replies}
				rt := &Retry{Next: s, Attempts: 3, Pause: func(n int) time.Duration { return time.Second << n }}
				req, _ := http.NewRequestWithContext(t.Context(), tc.method, "http://stock.internal/tea", nil)
				res, err := rt.RoundTrip(req)
				status := 0
				if res != nil {
					status = res.StatusCode
				}
				if status != tc.status || !errors.Is(err, tc.err) {
					t.Errorf("got status %d and error %v, want %d and %v", status, err, tc.status, tc.err)
				}
				if got := fmt.Sprint(s.times); got != tc.times {
					t.Errorf("requests were sent at %s, want %s", got, tc.times)
				}
				if res != nil {
					res.Body.Close()
				}
				if s.open != 0 {
					t.Errorf("%d bodies are still open", s.open)
				}
			})
		})
	}
	t.Run("the caller has no more time", func(t *testing.T) {
		synctest.Test(t, func(t *testing.T) {
			ctx, cancel := context.WithTimeout(t.Context(), 500*time.Millisecond)
			defer cancel()
			s := &script{t: t, start: time.Now(), replies: []any{answer(503)}}
			rt := &Retry{Next: s, Attempts: 3, Pause: func(int) time.Duration { return time.Minute }}
			req, _ := http.NewRequestWithContext(ctx, "GET", "http://stock.internal/tea", nil)
			_, err := rt.RoundTrip(req)
			if !errors.Is(err, context.DeadlineExceeded) {
				t.Errorf("got error %v, want %v", err, context.DeadlineExceeded)
			}
			if took := time.Since(s.start); took != 500*time.Millisecond {
				t.Errorf("took %v, want 500ms", took)
			}
		})
	})
}
