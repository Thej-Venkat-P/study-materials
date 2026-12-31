// Package a04 holds the solutions for "Databases and SQL".
package a04

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"strings"
)

// Names returns the names of all users in the city, sorted.
// If anything goes wrong, also in the middle of the rows, it returns only the error.
func Names(ctx context.Context, db *sql.DB, city string) ([]string, error) {
	rows, err := db.QueryContext(ctx, "SELECT name FROM users WHERE city = ? ORDER BY name", city)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var names []string
	for rows.Next() {
		var name string
		if err := rows.Scan(&name); err != nil {
			return nil, err
		}
		names = append(names, name)
	}
	if err := rows.Err(); err != nil {
		return nil, err
	}
	return names, nil
}

// ErrNotFound means that there is no such user.
var ErrNotFound = errors.New("user not found")

// Email returns the email address of the user. Without such a user the error is ErrNotFound.
// A user without an address (NULL) isn't an error: the result is "".
func Email(ctx context.Context, db *sql.DB, id int) (string, error) {
	var email sql.Null[string]
	err := db.QueryRowContext(ctx, "SELECT email FROM users WHERE id = ?", id).Scan(&email)
	if errors.Is(err, sql.ErrNoRows) {
		return "", ErrNotFound
	}
	if err != nil {
		return "", err
	}
	return email.V, nil // V is "" if the value was NULL
}

// ErrSort means that the list can't be sorted in this way.
var ErrSort = errors.New("can't sort by this column")

// SearchQuery returns the statement and its arguments for a search by city.
// sortBy comes from the user too: "name", "city", or "" for the default, which is name.
func SearchQuery(city, sortBy string) (query string, args []any, err error) {
	var order string
	switch sortBy {
	case "", "name":
		order = "name"
	case "city":
		order = "city"
	default:
		return "", nil, ErrSort
	}
	return "SELECT id, name, city FROM users WHERE city = ? ORDER BY " + order, []any{city}, nil
}

// WithTx runs f in a transaction. It commits if f returns nil. If f returns an error
// or panics, it rolls back, and the caller gets that error or panic.
func WithTx(ctx context.Context, db *sql.DB, f func(*sql.Tx) error) error {
	tx, err := db.BeginTx(ctx, nil)
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if err := f(tx); err != nil {
		return err
	}
	return tx.Commit()
}

// Execer is what *sql.DB, *sql.Tx and *sql.Conn have in common for writing.
type Execer interface {
	ExecContext(ctx context.Context, query string, args ...any) (sql.Result, error)
}

// InsertNames writes all names into the table users, several per statement but never more than
// perStatement: INSERT INTO users (name) VALUES (?), (?), (?)
func InsertNames(ctx context.Context, db Execer, names []string, perStatement int) error {
	for len(names) > 0 {
		n := min(perStatement, len(names))
		args := make([]any, n)
		for i, name := range names[:n] {
			args[i] = name
		}
		query := "INSERT INTO users (name) VALUES (?)" + strings.Repeat(", (?)", n-1)
		if _, err := db.ExecContext(ctx, query, args...); err != nil {
			return fmt.Errorf("insert %d names: %w", n, err)
		}
		names = names[n:]
	}
	return nil
}
