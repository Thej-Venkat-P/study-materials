package a04

import (
	"context"
	"database/sql"
	"database/sql/driver"
	"errors"
	"fmt"
	"io"
	"strings"
	"testing"
)

// fakeDB is a small driver for database/sql. It understands no SQL: it notes what it's asked
// and answers every query with the same rows. The tests use it from one goroutine only.
type fakeDB struct {
	log     []string       // BEGIN, COMMIT, ROLLBACK and all statements
	args    []driver.Value // the arguments of the last statement
	rows    []driver.Value // the answer to every query: rows with one column
	rowsErr error          // comes after the last row
}

// open returns a *sql.DB that talks to the fake.
func (f *fakeDB) open(t *testing.T) *sql.DB {
	t.Helper()
	db := sql.OpenDB(f)
	t.Cleanup(func() { db.Close() })
	return db
}

// note checks that the statement has as many question marks as arguments.
func (f *fakeDB) note(query string, args []driver.NamedValue) error {
	f.log = append(f.log, query)
	f.args = nil
	for _, a := range args {
		f.args = append(f.args, a.Value)
	}
	if want := strings.Count(query, "?"); want != len(args) {
		return fmt.Errorf("the statement has %d placeholders, but got %d arguments", want, len(args))
	}
	return nil
}

func (f *fakeDB) Connect(context.Context) (driver.Conn, error) { return fakeConn{f}, nil }
func (f *fakeDB) Driver() driver.Driver                        { return nil }

type fakeConn struct{ f *fakeDB }

func (c fakeConn) Prepare(string) (driver.Stmt, error) {
	return nil, errors.New("the fake has no prepared statements")
}
func (c fakeConn) Close() error { return nil }
func (c fakeConn) Begin() (driver.Tx, error) {
	c.f.log = append(c.f.log, "BEGIN")
	return fakeTx(c), nil
}

func (c fakeConn) ExecContext(_ context.Context, query string, args []driver.NamedValue) (driver.Result, error) {
	return driver.RowsAffected(1), c.f.note(query, args)
}

func (c fakeConn) QueryContext(_ context.Context, query string, args []driver.NamedValue) (driver.Rows, error) {
	if err := c.f.note(query, args); err != nil {
		return nil, err
	}
	return &fakeRows{f: c.f}, nil
}

type fakeTx struct{ f *fakeDB }

func (tx fakeTx) Commit() error   { tx.f.log = append(tx.f.log, "COMMIT"); return nil }
func (tx fakeTx) Rollback() error { tx.f.log = append(tx.f.log, "ROLLBACK"); return nil }

type fakeRows struct {
	f    *fakeDB
	next int
}

func (r *fakeRows) Columns() []string { return []string{"value"} }
func (r *fakeRows) Close() error      { return nil }

func (r *fakeRows) Next(dest []driver.Value) error {
	if r.next < len(r.f.rows) {
		dest[0] = r.f.rows[r.next]
		r.next++
		return nil
	}
	if r.f.rowsErr != nil {
		return r.f.rowsErr
	}
	return io.EOF
}
