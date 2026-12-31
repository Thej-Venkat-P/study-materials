// Package a04 holds the exercises for "Databases and SQL".
// Replace each TODO with your solution, then run
//
//	go test ./exercises/a04...
//
// The tests bring their own small database driver (fakedb_test.go). It notes every statement
// and answers with prepared rows, so nothing has to be installed.
package a04

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
)

// Names returns the names of all users in the city, sorted.
// If anything goes wrong, also in the middle of the rows, it returns only the error.
func Names(ctx context.Context, db *sql.DB, city string) ([]string, error) {
	return nil, nil // TODO: exercise 1
}

// ErrNotFound means that there is no such user.
var ErrNotFound = errors.New("user not found")

// Email returns the email address of the user. Without such a user the error is ErrNotFound.
// A user without an address (NULL) isn't an error: the result is "".
func Email(ctx context.Context, db *sql.DB, id int) (string, error) {
	return "", nil // TODO: exercise 2
}

// ErrSort means that the list can't be sorted in this way.
var ErrSort = errors.New("can't sort by this column")

// SearchQuery returns the statement and its arguments for a search by city.
// sortBy comes from the user too: "name", "city", or "" for the default, which is name.
func SearchQuery(city, sortBy string) (query string, args []any, err error) { // TODO: exercise 3, make it safe
	if sortBy == "" {
		sortBy = "name"
	}
	query = fmt.Sprintf("SELECT id, name, city FROM users WHERE city = '%s' ORDER BY %s", city, sortBy)
	return query, nil, nil
}

// WithTx runs f in a transaction. It commits if f returns nil. If f returns an error
// or panics, it rolls back, and the caller gets that error or panic.
func WithTx(ctx context.Context, db *sql.DB, f func(*sql.Tx) error) error {
	return nil // TODO: exercise 4
}

// Execer is what *sql.DB, *sql.Tx and *sql.Conn have in common for writing.
type Execer interface {
	ExecContext(ctx context.Context, query string, args ...any) (sql.Result, error)
}

// InsertNames writes all names into the table users, several per statement but never more than
// perStatement: INSERT INTO users (name) VALUES (?), (?), (?)
func InsertNames(ctx context.Context, db Execer, names []string, perStatement int) error {
	return nil // TODO: exercise 5
}
