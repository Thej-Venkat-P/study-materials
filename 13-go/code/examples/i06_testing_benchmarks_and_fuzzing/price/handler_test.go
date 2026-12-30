package price

import (
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestHandler(t *testing.T) {
	rec := httptest.NewRecorder()
	req := httptest.NewRequest("GET", "/cents?price=12.50", nil)
	Handler().ServeHTTP(rec, req)
	if rec.Code != http.StatusOK || rec.Body.String() != "1250\n" {
		t.Errorf("got %d %q, want 200 and 1250", rec.Code, rec.Body)
	}
}

func TestHandlerOverHTTP(t *testing.T) {
	srv := httptest.NewServer(Handler()) // a real server on 127.0.0.1
	defer srv.Close()

	res, err := srv.Client().Get(srv.URL + "/cents?price=abc")
	if err != nil {
		t.Fatal(err)
	}
	defer res.Body.Close()
	body, _ := io.ReadAll(res.Body)
	if res.StatusCode != http.StatusBadRequest {
		t.Errorf("status %d, want 400, body %q", res.StatusCode, body)
	}
}
