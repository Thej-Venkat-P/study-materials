package a04

import (
	"context"
	"database/sql"
	"database/sql/driver"
	"errors"
	"slices"
	"strings"
	"testing"
)

func TestNames(t *testing.T) {
	fake := &fakeDB{rows: []driver.Value{"Ada", "Linus"}}
	db := fake.open(t)
	got, err := Names(t.Context(), db, "Paris")
	if err != nil || !slices.Equal(got, []string{"Ada", "Linus"}) {
		t.Errorf("Names = %v, %v, want [Ada Linus] and no error", got, err)
	}
	if !slices.Equal(fake.args, []driver.Value{"Paris"}) {
		t.Errorf("arguments of the statement: %v, want [Paris]", fake.args)
	}

	t.Run("the connection breaks after two rows", func(t *testing.T) {
		fake := &fakeDB{rows: []driver.Value{"Ada", "Linus"}, rowsErr: errors.New("connection lost")}
		got, err := Names(t.Context(), fake.open(t), "Paris")
		if err == nil || got != nil {
			t.Errorf("Names = %v, %v, want no names and an error", got, err)
		}
	})
	t.Run("a NULL in the middle", func(t *testing.T) {
		fake := &fakeDB{rows: []driver.Value{"Ada", nil, "Linus"}}
		db := fake.open(t)
		if got, err := Names(t.Context(), db, "Paris"); err == nil || got != nil {
			t.Errorf("Names = %v, %v, want no names and an error", got, err)
		}
		if n := db.Stats().InUse; n != 0 {
			t.Errorf("%d connection is still in use: Close is missing", n)
		}
	})
}

func TestEmail(t *testing.T) {
	tests := []struct {
		name string
		rows []driver.Value
		want string
		err  error
	}{
		{"with address", []driver.Value{"ada@example.com"}, "ada@example.com", nil},
		{"without address", []driver.Value{nil}, "", nil},
		{"no such user", nil, "", ErrNotFound},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			fake := &fakeDB{rows: tc.rows}
			got, err := Email(t.Context(), fake.open(t), 7)
			if got != tc.want || !errors.Is(err, tc.err) {
				t.Errorf("Email(7) = %q, %v, want %q, %v", got, err, tc.want, tc.err)
			}
		})
	}
	t.Run("other errors", func(t *testing.T) {
		fake := &fakeDB{rowsErr: errors.New("connection lost")}
		if _, err := Email(t.Context(), fake.open(t), 7); err == nil || errors.Is(err, ErrNotFound) {
			t.Errorf("got %v, want the error of the database", err)
		}
	})
}

func TestSearchQuery(t *testing.T) {
	for _, city := range []string{"Paris", "x' OR '1'='1", "'; DROP TABLE users; --"} {
		query, args, err := SearchQuery(city, "")
		if err != nil {
			t.Fatalf("SearchQuery(%q): %v", city, err)
		}
		if strings.Contains(query, city) {
			t.Errorf("the input is part of the statement: %s", query)
		}
		if len(args) != 1 || args[0] != city {
			t.Errorf("args = %v, want [%s]", args, city)
		}
	}
	for sortBy, want := range map[string]string{"": "ORDER BY name", "name": "ORDER BY name", "city": "ORDER BY city"} {
		if query, _, err := SearchQuery("Paris", sortBy); err != nil || !strings.HasSuffix(query, want) {
			t.Errorf("sort by %q: %s, %v, want ... %s", sortBy, query, err, want)
		}
	}
	for _, bad := range []string{"password", "name; DROP TABLE users", "(SELECT 1)"} {
		if query, _, err := SearchQuery("Paris", bad); !errors.Is(err, ErrSort) {
			t.Errorf("sort by %q: %s, %v, want ErrSort", bad, query, err)
		}
	}
}

func TestWithTx(t *testing.T) {
	insert := func(tx *sql.Tx) error {
		_, err := tx.Exec("INSERT")
		return err
	}
	errOops := errors.New("oops")
	tests := []struct {
		name string
		f    func(*sql.Tx) error
		log  []string
		err  error
	}{
		{"success", insert, []string{"BEGIN", "INSERT", "COMMIT"}, nil},
		{"error", func(tx *sql.Tx) error { insert(tx); return errOops }, []string{"BEGIN", "INSERT", "ROLLBACK"}, errOops},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			fake := &fakeDB{}
			if err := WithTx(t.Context(), fake.open(t), tc.f); !errors.Is(err, tc.err) {
				t.Errorf("WithTx = %v, want %v", err, tc.err)
			}
			if !slices.Equal(fake.log, tc.log) {
				t.Errorf("the database saw %v, want %v", fake.log, tc.log)
			}
		})
	}
	t.Run("panic", func(t *testing.T) {
		fake := &fakeDB{}
		db := fake.open(t)
		func() {
			defer func() {
				if r := recover(); r != "oops" {
					t.Errorf("the caller sees the panic %v, want oops", r)
				}
			}()
			WithTx(t.Context(), db, func(*sql.Tx) error { panic("oops") })
		}()
		if want := []string{"BEGIN", "ROLLBACK"}; !slices.Equal(fake.log, want) {
			t.Errorf("the database saw %v, want %v", fake.log, want)
		}
	})
}

// recorder is a fake for the interface Execer. It fails at statement number failAt (from 1).
type recorder struct {
	queries []string
	names   []string
	failAt  int
}

func (r *recorder) ExecContext(_ context.Context, query string, args ...any) (sql.Result, error) {
	r.queries = append(r.queries, query)
	if len(r.queries) == r.failAt {
		return nil, errors.New("disk full")
	}
	for _, a := range args {
		name, _ := a.(string)
		r.names = append(r.names, name)
	}
	return driver.RowsAffected(len(args)), nil
}

func TestInsertNames(t *testing.T) {
	names := []string{"Ada", "Grace", "Linus", "O'Neill", "Ken"}
	r := &recorder{}
	if err := InsertNames(t.Context(), r, names, 2); err != nil {
		t.Fatal(err)
	}
	want := []string{
		"INSERT INTO users (name) VALUES (?), (?)",
		"INSERT INTO users (name) VALUES (?), (?)",
		"INSERT INTO users (name) VALUES (?)",
	}
	if !slices.Equal(r.queries, want) {
		t.Errorf("5 names, 2 per statement:\ngot  %q\nwant %q", r.queries, want)
	}
	if !slices.Equal(r.names, names) {
		t.Errorf("arguments %q, want %q", r.names, names)
	}
	r = &recorder{}
	if err := InsertNames(t.Context(), r, nil, 2); err != nil || len(r.queries) != 0 {
		t.Errorf("no names: %v, statements %q, want none", err, r.queries)
	}
	r = &recorder{failAt: 2}
	if err := InsertNames(t.Context(), r, names, 2); err == nil || len(r.queries) != 2 {
		t.Errorf("statement 2 fails: got error %v after %d statements, want an error after 2", err, len(r.queries))
	}
}
