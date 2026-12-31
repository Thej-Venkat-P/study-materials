package main

import (
	"bytes"
	"context"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"strconv"
	"strings"
	"sync"
	"testing"
	"testing/synctest"
	"time"

	"golang.org/x/time/rate"
)

// Placeholders. No real key belongs in a test.
const (
	adaKey   = "ada-test-key"
	bobKey   = "bob-test-key"
	modelKey = "model-test-key"
)

func testConfig() Config {
	return Config{
		Clients:   map[string]string{"ada": adaKey, "bob": bobKey},
		ModelURL:  "http://model.example/generate",
		ModelKey:  modelKey,
		Rate:      rate.Inf, // only TestLimit has a limit
		Attempts:  3,
		Backoff:   100 * time.Millisecond,
		Timeout:   10 * time.Second,
		CacheTTL:  time.Hour,
		CacheSize: 100,
	}
}

// setup is a gateway with a fake model behind it. Both use a network in memory.
type setup struct {
	model  *FakeModel
	client *http.Client
	log    *bytes.Buffer
}

func start(t *testing.T, cfg Config, model *FakeModel) *setup {
	t.Helper()
	model.Key = modelKey
	log := &bytes.Buffer{}
	g, err := New(cfg, httptest.NewTestServer(t, model).Client(), slog.New(slog.NewTextHandler(log, nil)))
	if err != nil {
		t.Fatal(err)
	}
	return &setup{model, httptest.NewTestServer(t, g.Handler()).Client(), log}
}

// post sends a request and returns the answer without reading its body.
func (s *setup) post(ctx context.Context, key, body string) (*http.Response, error) {
	req, err := http.NewRequestWithContext(ctx, "POST", "http://gateway.example/generate", strings.NewReader(body))
	if err != nil {
		return nil, err
	}
	req.Header.Set("Authorization", "Bearer "+key)
	return s.client.Do(req)
}

// ask sends a request and returns the status, the X-Cache header and the body.
func (s *setup) ask(t *testing.T, key, body string) (status int, cache, text string) {
	t.Helper()
	res, err := s.post(t.Context(), key, body)
	if err != nil {
		t.Error(err)
		return 0, "", ""
	}
	defer res.Body.Close()
	data, err := io.ReadAll(res.Body)
	if err != nil {
		t.Error(err)
	}
	return res.StatusCode, res.Header.Get("X-Cache"), string(data)
}

func (s *setup) wantCalls(t *testing.T, want int64) {
	t.Helper()
	if got := s.model.calls.Load(); got != want {
		t.Errorf("the model was called %d times, want %d", got, want)
	}
}

func TestAnswer(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{})
		tests := []struct {
			key, body string
			status    int
			answer    string
		}{
			{adaKey, `{"prompt": "why Go?"}`, 200, `{"text":"You asked: why Go?"}`},
			{adaKey, `{"prompt": ""}`, 400, `want a body like {"prompt": "Hello"}` + "\n"},
			{adaKey, `{"promt": "x"}`, 400, `want a body like {"prompt": "Hello"}` + "\n"},
			{adaKey, `{"prompt": "` + strings.Repeat("x", maxBody) + `"}`, 400, `want a body like {"prompt": "Hello"}` + "\n"},
			{"wrong", `{"prompt": "x"}`, 401, "unknown key\n"},
			{"", `{"prompt": "x"}`, 401, "unknown key\n"},
			{modelKey, `{"prompt": "x"}`, 401, "unknown key\n"},
		}
		for _, tc := range tests {
			status, _, answer := s.ask(t, tc.key, tc.body)
			if status != tc.status || answer != tc.answer {
				t.Errorf("key %q, body %.40q: got %d %q, want %d %q", tc.key, tc.body, status, answer, tc.status, tc.answer)
			}
		}
		s.wantCalls(t, 1)
	})
}

func TestNoKeysNoGateway(t *testing.T) {
	for name, change := range map[string]func(*Config){
		"no clients":       func(c *Config) { c.Clients = nil },
		"no model key":     func(c *Config) { c.ModelKey = "" },
		"empty client key": func(c *Config) { c.Clients = map[string]string{"ada": ""} },
		"key used twice":   func(c *Config) { c.Clients = map[string]string{"ada": adaKey, "eve": adaKey} },
	} {
		cfg := testConfig()
		change(&cfg)
		if _, err := New(cfg, http.DefaultClient, slog.New(slog.DiscardHandler)); err == nil {
			t.Errorf("%s: New returned no error", name)
		}
	}
	empty := func(string) string { return "" }
	if err := run(t.Context(), empty, 0, 0, io.Discard); err == nil {
		t.Error("run started without any keys")
	}
}

func TestParseClients(t *testing.T) {
	got, err := parseClients("ada:k1, bob:k2")
	if err != nil || len(got) != 2 || got["ada"] != "k1" || got["bob"] != "k2" {
		t.Errorf("got %v, %v, want ada and bob", got, err)
	}
	for _, text := range []string{"", "ada", "ada:", ":secret", "ada:secret,", "ada:secret,ada:secret2"} {
		if got, err := parseClients(text); err == nil {
			t.Errorf("parseClients(%q) = %v, want an error", text, got)
		} else if strings.Contains(err.Error(), "secret") {
			t.Errorf("parseClients(%q): the error shows the key: %v", text, err)
		}
	}
}

func TestLimit(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		cfg := testConfig()
		cfg.Rate, cfg.Burst = 0.5, 2 // two at once, then one every two seconds
		s := start(t, cfg, &FakeModel{})
		for i, want := range []int{200, 200, 429, 429} {
			if status, _, _ := s.ask(t, adaKey, `{"prompt": "hi"}`); status != want {
				t.Errorf("request %d: status %d, want %d", i+1, status, want)
			}
		}
		if status, _, _ := s.ask(t, bobKey, `{"prompt": "hi"}`); status != 200 {
			t.Errorf("another client: status %d, want 200", status)
		}

		res, err := s.post(t.Context(), adaKey, `{"prompt": "hi"}`)
		if err != nil {
			t.Fatal(err)
		}
		res.Body.Close()
		seconds, err := strconv.Atoi(res.Header.Get("Retry-After"))
		if err != nil || seconds != 2 {
			t.Fatalf("Retry-After = %q, want 2", res.Header.Get("Retry-After"))
		}
		time.Sleep(time.Duration(seconds) * time.Second) // the clock of the bubble jumps
		if status, _, _ := s.ask(t, adaKey, `{"prompt": "hi"}`); status != 200 {
			t.Errorf("after %d seconds: status %d, want 200", seconds, status)
		}
	})
}

func TestCache(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Pause: time.Second})
		steps := []struct {
			name, key, cache string
			wait             time.Duration
		}{
			{"first question", adaKey, "miss", 0},
			{"same question", adaKey, "hit", 0},
			{"another client", bobKey, "miss", 0},
			{"after 59 minutes", adaKey, "hit", 59 * time.Minute},
			{"after 61 minutes", adaKey, "miss", 2 * time.Minute},
		}
		for _, step := range steps {
			time.Sleep(step.wait)
			status, cache, text := s.ask(t, step.key, `{"prompt": "tea?"}`)
			if status != 200 || cache != step.cache || text != `{"text":"You asked: tea?"}` {
				t.Errorf("%s: got %d %s %s, want 200 %s and the answer", step.name, status, cache, text, step.cache)
			}
		}
		s.wantCalls(t, 3)
	})
}

func TestCacheSize(t *testing.T) {
	c := cache{ttl: time.Hour, size: 10, entries: map[string]entry{}}
	for i := range 1000 {
		c.put(strconv.Itoa(i), Answer{})
	}
	if _, ok := c.get("999"); !ok || len(c.entries) != 10 {
		t.Errorf("%d entries, newest there: %t, want 10 and true", len(c.entries), ok)
	}
}

func TestSameQuestionAtTheSameTime(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Pause: time.Second})
		var wg sync.WaitGroup
		for range 10 {
			wg.Go(func() {
				if status, _, text := s.ask(t, adaKey, `{"prompt": "tea?"}`); status != 200 || !strings.Contains(text, "tea?") {
					t.Errorf("got %d %s, want 200 and the answer", status, text)
				}
			})
		}
		wg.Wait()
		s.wantCalls(t, 1)
	})
}

// Two callers wait for the same answer. The one who started the work leaves.
func TestFirstCallerLeaves(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Pause: time.Second})
		ctx, leave := context.WithCancel(t.Context())
		first := make(chan error)
		go func() {
			_, err := s.post(ctx, adaKey, `{"prompt": "tea?"}`)
			first <- err
		}()
		synctest.Wait() // now the model is working for the first caller

		second := make(chan int)
		go func() {
			status, _, _ := s.ask(t, adaKey, `{"prompt": "tea?"}`)
			second <- status
		}()
		synctest.Wait()
		leave()
		if err := <-first; err == nil {
			t.Error("the first caller got an answer, although it had left")
		}
		if status := <-second; status != 200 {
			t.Errorf("the second caller got %d, want 200", status)
		}
		s.wantCalls(t, 1)
	})
}

func TestRetry(t *testing.T) {
	tests := []struct {
		name   string
		fail   func(call int) bool
		status int
		calls  int64
	}{
		{"works at the third attempt", func(call int) bool { return call < 3 }, 200, 3},
		{"never works", func(int) bool { return true }, 503, 3},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			synctest.Test(t, func(t *testing.T) {
				s := start(t, testConfig(), &FakeModel{Fail: tc.fail})
				begin := time.Now()
				if status, _, text := s.ask(t, adaKey, `{"prompt": "x"}`); status != tc.status {
					t.Errorf("got %d %s, want %d", status, text, tc.status)
				}
				if took := time.Since(begin); took > 300*time.Millisecond {
					t.Errorf("the pauses took %v, want at most 100ms + 200ms", took)
				}
				s.wantCalls(t, tc.calls)
			})
		})
	}
}

// A wrong key for the model is our mistake. Trying again wouldn't help.
func TestNoRetryForOurMistake(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		cfg := testConfig()
		cfg.ModelKey = "expired-test-key"
		s := start(t, cfg, &FakeModel{})
		if status, _, text := s.ask(t, adaKey, `{"prompt": "x"}`); status != 502 {
			t.Errorf("got %d %s, want 502", status, text)
		}
		s.wantCalls(t, 1)
	})
}

func TestRetryBudget(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Fail: func(int) bool { return true }})
		for i := range 200 {
			s.ask(t, adaKey, `{"prompt": "question `+strconv.Itoa(i)+`"}`)
		}
		// 200 requests, 10 retries that were saved up, and one more for every 10 requests.
		if got := s.model.calls.Load(); got < 220 || got > 231 {
			t.Errorf("%d calls for 200 requests, want about 230 and not 600", got)
		}
	})
}

func TestTimeout(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Pause: time.Hour})
		for _, body := range []string{`{"prompt": "x"}`, `{"prompt": "x", "stream": true}`} {
			begin := time.Now()
			status, _, text := s.ask(t, adaKey, body)
			if took := time.Since(begin); took != 10*time.Second {
				t.Errorf("%s: took %v, want 10s", body, took)
			}
			if status != 504 {
				t.Errorf("%s: got %d %s, want 504", body, status, text)
			}
		}
	})
}

// Every word must arrive when the model has written it, and not all together at the end.
func TestStream(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Pause: time.Second})
		begin := time.Now()
		res, err := s.post(t.Context(), adaKey, `{"prompt": "tea?", "stream": true}`)
		if err != nil {
			t.Fatal(err)
		}
		defer res.Body.Close()
		if got := res.Header.Get("Content-Type"); got != "text/event-stream" {
			t.Errorf("Content-Type %q, want text/event-stream", got)
		}
		buf := make([]byte, 1000)
		for i, want := range []string{`data: {"text":"You"}`, `data: {"text":"asked:"}`, `data: {"text":"tea?"}`} {
			n, err := res.Body.Read(buf)
			if err != nil {
				t.Fatal(err)
			}
			if got := strings.TrimSpace(string(buf[:n])); !strings.HasPrefix(got, want) {
				t.Errorf("part %d: %q, want %q", i+1, got, want)
			}
			if took, want := time.Since(begin), time.Duration(i+1)*time.Second; took != want {
				t.Errorf("part %d came after %v, want %v", i+1, took, want)
			}
		}
	})
}

func TestStreamStopsWithTheClient(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Pause: time.Second})
		ctx, leave := context.WithCancel(t.Context())
		long := strings.Repeat("word ", 1000)
		res, err := s.post(ctx, adaKey, `{"prompt": "`+long+`", "stream": true}`)
		if err != nil {
			t.Fatal(err)
		}
		defer res.Body.Close()
		time.Sleep(5500 * time.Millisecond) // the first word took one second already
		leave()
		time.Sleep(time.Hour)
		if got := s.model.words.Load(); got != 6 {
			t.Errorf("the model wrote %d words, want 6: the client left after 6.5 seconds", got)
		}
	})
}

func TestBrokenStream(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		model := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			io.WriteString(w, "data: {\"text\":\"You\"}\n\n")
			http.NewResponseController(w).Flush()
			<-r.Context().Done() // and then nothing more
		})
		g, err := New(testConfig(), httptest.NewTestServer(t, model).Client(), slog.New(slog.DiscardHandler))
		if err != nil {
			t.Fatal(err)
		}
		s := &setup{client: httptest.NewTestServer(t, g.Handler()).Client()}
		_, _, text := s.ask(t, adaKey, `{"prompt": "x", "stream": true}`)
		if want := "data: {\"text\":\"You\"}\n\nevent: error\ndata: the answer is incomplete\n\n"; text != want {
			t.Errorf("got %q, want %q", text, want)
		}
	})
}

func TestMetrics(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Fail: func(call int) bool { return call == 1 }})
		s.ask(t, adaKey, `{"prompt": "x"}`)
		s.ask(t, adaKey, `{"prompt": "x"}`)
		s.ask(t, "wrong", `{"prompt": "x"}`)

		req := httptest.NewRequest("GET", "http://gateway.example/metrics", nil)
		req.RequestURI = "" // it is used by a client
		for _, tc := range []struct{ key, want string }{
			{"wrong", "unknown key\n"},
			{adaKey, `gateway_cache_hits_total 1
gateway_requests_total{client="ada",status="200"} 2
gateway_requests_total{client="unknown",status="401"} 2
gateway_retries_total 1
`},
		} {
			req.Header.Set("Authorization", "Bearer "+tc.key)
			res, err := s.client.Do(req)
			if err != nil {
				t.Fatal(err)
			}
			got, _ := io.ReadAll(res.Body)
			res.Body.Close()
			if string(got) != tc.want {
				t.Errorf("metrics with key %q:\n%swant\n%s", tc.key, got, tc.want)
			}
		}
	})
}

func TestTheLogKeepsSecrets(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := start(t, testConfig(), &FakeModel{Fail: func(call int) bool { return call > 1 }})
		s.ask(t, adaKey, `{"prompt": "my diagnosis"}`)
		s.ask(t, adaKey, `{"prompt": "my diagnosis, part 2"}`) // fails
		s.ask(t, adaKey, `{"prompt": "my diagnosis", "stream": true}`)
		s.ask(t, "bob-test-kex", `{"prompt": "my diagnosis"}`)
		synctest.Wait()
		log := s.log.String()
		if lines := strings.Count(log, "msg=request"); lines != 4 {
			t.Errorf("%d requests in the log, want 4:\n%s", lines, log)
		}
		for _, secret := range []string{adaKey, modelKey, "bob-test-kex", "diagnosis"} {
			if strings.Contains(log, secret) {
				t.Errorf("the log contains %q:\n%s", secret, log)
			}
		}
	})
}
