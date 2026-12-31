package main

import (
	"context"
	"database/sql"
	"fmt"
	"path/filepath"
	"sync"
	"testing"
)

// openTest returns an empty database that disappears after the test.
func openTest(t testing.TB) *sql.DB {
	t.Helper()
	db, err := Open(context.Background(), filepath.Join(t.TempDir(), "test.db"))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { db.Close() })
	return db
}

func mustExec(t testing.TB, db *sql.DB, query string, args ...any) {
	t.Helper()
	if _, err := db.Exec(query, args...); err != nil {
		t.Fatal(err)
	}
}

func TestLoginRefusesInjection(t *testing.T) {
	db := openTest(t)
	mustExec(t, db, "INSERT INTO users (name, email, city) VALUES ('Ada', 'ada@example.com', 'London')")
	for _, input := range []string{"x' OR '1'='1", "' --", "ada@example.com' --", "O'Neill"} {
		n, err := login(t.Context(), db, "Ada", input)
		if err != nil || n != 0 {
			t.Errorf("login with %q: %d rows, %v, want 0 rows", input, n, err)
		}
	}
	if n, err := login(t.Context(), db, "Ada", "ada@example.com"); n != 1 || err != nil {
		t.Errorf("the right address: %d rows, %v, want 1", n, err)
	}
}

func TestTransfersAtTheSameTime(t *testing.T) {
	db := openTest(t)
	mustExec(t, db, "INSERT INTO accounts VALUES ('ada', 1000), ('grace', 0)")
	var wg sync.WaitGroup
	for range 40 { // money for 10 of them
		wg.Go(func() { Transfer(t.Context(), db, "ada", "grace", 100) })
	}
	wg.Wait()
	if got, want := balances(t.Context(), db), "ada=0 grace=1000"; got != want {
		t.Errorf("got %s, want %s", got, want)
	}
}

// BenchmarkInsert writes 200 rows per round, in three ways.
func BenchmarkInsert(b *testing.B) {
	const rows = 200
	const query = "INSERT INTO users (name, city) VALUES (?, ?)"
	names := make([]string, rows)
	for i := range names {
		names[i] = fmt.Sprint("user", i)
	}
	b.Run("way=single", func(b *testing.B) {
		db := openTest(b)
		for b.Loop() {
			for _, name := range names {
				mustExec(b, db, query, name, "Paris") // each one is its own transaction
			}
		}
	})
	b.Run("way=tx", func(b *testing.B) {
		db := openTest(b)
		for b.Loop() {
			tx, err := db.Begin()
			if err != nil {
				b.Fatal(err)
			}
			for _, name := range names {
				if _, err := tx.Exec(query, name, "Paris"); err != nil {
					b.Fatal(err)
				}
			}
			if err := tx.Commit(); err != nil {
				b.Fatal(err)
			}
		}
	})
	b.Run("way=prepared", func(b *testing.B) {
		db := openTest(b)
		for b.Loop() {
			tx, err := db.Begin()
			if err != nil {
				b.Fatal(err)
			}
			stmt, err := tx.Prepare(query)
			if err != nil {
				b.Fatal(err)
			}
			for _, name := range names {
				if _, err := stmt.Exec(name, "Paris"); err != nil {
					b.Fatal(err)
				}
			}
			stmt.Close()
			if err := tx.Commit(); err != nil {
				b.Fatal(err)
			}
		}
	})
}
