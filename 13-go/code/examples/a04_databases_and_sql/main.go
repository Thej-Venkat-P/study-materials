// Databases and SQL: a runnable tour of the lesson, with SQLite in a temporary folder.
//
//	go run ./examples/a04...
//	go test ./examples/a04...
//	go test -run '^$' -bench . ./examples/a04...
package main

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"time"

	_ "modernc.org/sqlite" // registers the driver under the name "sqlite"
)

const schema = `
CREATE TABLE users (
	id    INTEGER PRIMARY KEY,
	name  TEXT NOT NULL,
	email TEXT,
	city  TEXT NOT NULL
);
CREATE TABLE accounts (
	name  TEXT PRIMARY KEY,
	cents INTEGER NOT NULL CHECK (cents >= 0)
);`

// Open opens the database file and creates the tables.
func Open(ctx context.Context, path string) (*sql.DB, error) {
	db, err := sql.Open("sqlite", path+"?_pragma=busy_timeout(5000)&_pragma=journal_mode(WAL)")
	if err != nil {
		return nil, err
	}
	if _, err := db.ExecContext(ctx, schema); err != nil { // the first real connection
		db.Close()
		return nil, fmt.Errorf("create tables: %w", err)
	}
	return db, nil
}

func main() {
	if err := run(context.Background()); err != nil {
		log.Fatal(err)
	}
}

func run(ctx context.Context) error {
	dir, err := os.MkdirTemp("", "a04-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(dir)
	db, err := Open(ctx, filepath.Join(dir, "shop.db"))
	if err != nil {
		return err
	}
	defer db.Close()

	for _, section := range []func(context.Context, *sql.DB) error{
		insert, oneRow, manyRows, nulls, injection, transactions, pool, timeouts,
	} {
		if err := section(ctx, db); err != nil {
			return err
		}
	}
	return inMemory(ctx)
}

func insert(ctx context.Context, db *sql.DB) error {
	fmt.Println("== 1. writing ==")
	res, err := db.ExecContext(ctx,
		"INSERT INTO users (name, email, city) VALUES (?, ?, ?)", "Ada", "ada@example.com", "London")
	if err != nil {
		return err
	}
	id, _ := res.LastInsertId()
	fmt.Println("new id:", id)

	_, err = db.ExecContext(ctx,
		"INSERT INTO users (name, email, city) VALUES (?, ?, ?), (?, ?, ?)",
		"Grace", nil, "New York", "Linus", "linus@example.com", "London")
	if err != nil {
		return err
	}
	res, err = db.ExecContext(ctx, "UPDATE users SET city = ? WHERE city = ?", "Paris", "London")
	if err != nil {
		return err
	}
	n, _ := res.RowsAffected()
	fmt.Println("changed rows:", n)
	return nil
}

// User is one row of the table users.
type User struct {
	ID   int
	Name string
	City string
}

// ErrNotFound means that there is no such row.
var ErrNotFound = errors.New("not found")

// UserByID returns one user, or ErrNotFound.
func UserByID(ctx context.Context, db *sql.DB, id int) (User, error) {
	var u User
	err := db.QueryRowContext(ctx, "SELECT id, name, city FROM users WHERE id = ?", id).
		Scan(&u.ID, &u.Name, &u.City)
	if errors.Is(err, sql.ErrNoRows) {
		return User{}, fmt.Errorf("user %d: %w", id, ErrNotFound)
	}
	if err != nil {
		return User{}, fmt.Errorf("user %d: %w", id, err)
	}
	return u, nil
}

func oneRow(ctx context.Context, db *sql.DB) error {
	fmt.Println("\n== 2. one row ==")
	fmt.Println(UserByID(ctx, db, 1))
	fmt.Println(UserByID(ctx, db, 99))
	return nil
}

// UsersIn returns all users of a city, sorted by name.
func UsersIn(ctx context.Context, db *sql.DB, city string) ([]User, error) {
	rows, err := db.QueryContext(ctx,
		"SELECT id, name, city FROM users WHERE city = ? ORDER BY name", city)
	if err != nil {
		return nil, err
	}
	defer rows.Close() // gives the connection back to the pool

	var users []User
	for rows.Next() {
		var u User
		if err := rows.Scan(&u.ID, &u.Name, &u.City); err != nil {
			return nil, err
		}
		users = append(users, u)
	}
	return users, rows.Err() // did the loop end because of an error?
}

func manyRows(ctx context.Context, db *sql.DB) error {
	fmt.Println("\n== 3. many rows ==")
	users, err := UsersIn(ctx, db, "Paris")
	fmt.Println(users, err)
	return err
}

func nulls(ctx context.Context, db *sql.DB) error {
	fmt.Println("\n== 4. NULL ==")
	const query = "SELECT email FROM users WHERE name = ?"
	var plain string
	fmt.Println(db.QueryRowContext(ctx, query, "Grace").Scan(&plain))

	for _, name := range []string{"Ada", "Grace"} {
		var email sql.Null[string] // since Go 1.22
		if err := db.QueryRowContext(ctx, query, name).Scan(&email); err != nil {
			return err
		}
		fmt.Printf("%s: %q valid=%t\n", name, email.V, email.Valid)
	}
	return nil
}

// loginWrong builds the statement from the input. Never do this.
func loginWrong(ctx context.Context, db *sql.DB, name, email string) (int, error) {
	query := fmt.Sprintf("SELECT count(*) FROM users WHERE name = '%s' AND email = '%s'", name, email)
	var n int
	err := db.QueryRowContext(ctx, query).Scan(&n)
	return n, err
}

// login sends the statement and the values separately.
func login(ctx context.Context, db *sql.DB, name, email string) (int, error) {
	var n int
	err := db.QueryRowContext(ctx,
		"SELECT count(*) FROM users WHERE name = ? AND email = ?", name, email).Scan(&n)
	return n, err
}

func injection(ctx context.Context, db *sql.DB) error {
	fmt.Println("\n== 5. SQL injection ==")
	const input = "x' OR '1'='1"
	n, err := loginWrong(ctx, db, "Ada", input)
	fmt.Println("statement from the input:", n, "rows match", err)
	n, err = login(ctx, db, "Ada", input)
	fmt.Println("with placeholders:       ", n, "rows match", err)
	return err
}

// Transfer moves money from one account to another: both changes, or none.
func Transfer(ctx context.Context, db *sql.DB, from, to string, cents int) error {
	tx, err := db.BeginTx(ctx, nil)
	if err != nil {
		return err
	}
	defer tx.Rollback() // does nothing after a Commit

	for _, step := range []struct {
		name   string
		change int
	}{{to, cents}, {from, -cents}} {
		res, err := tx.ExecContext(ctx,
			"UPDATE accounts SET cents = cents + ? WHERE name = ?", step.change, step.name)
		if err != nil {
			return fmt.Errorf("account %s: %w", step.name, err)
		}
		if n, err := res.RowsAffected(); err != nil || n != 1 {
			return errors.Join(fmt.Errorf("account %s: %w", step.name, ErrNotFound), err)
		}
	}
	return tx.Commit()
}

func balances(ctx context.Context, db *sql.DB) string {
	var text string
	err := db.QueryRowContext(ctx,
		"SELECT group_concat(name || '=' || cents, ' ' ORDER BY name) FROM accounts").Scan(&text)
	if err != nil {
		return err.Error()
	}
	return text
}

func transactions(ctx context.Context, db *sql.DB) error {
	fmt.Println("\n== 6. transactions ==")
	if _, err := db.ExecContext(ctx, "INSERT INTO accounts VALUES ('ada', 1000), ('grace', 500)"); err != nil {
		return err
	}
	fmt.Println(Transfer(ctx, db, "ada", "grace", 300), "|", balances(ctx, db))
	fmt.Println(Transfer(ctx, db, "ada", "grace", 5000), "|", balances(ctx, db))
	fmt.Println(Transfer(ctx, db, "nobody", "grace", 1), "|", balances(ctx, db))
	return nil
}

func pool(ctx context.Context, db *sql.DB) error {
	fmt.Println("\n== 7. the pool, and a forgotten Close ==")
	db.SetMaxOpenConns(1)
	defer db.SetMaxOpenConns(0) // 0: no limit, the default

	rows, err := db.QueryContext(ctx, "SELECT name FROM users")
	if err != nil {
		return err
	}
	rows.Next() // one row read, and no Close

	short, cancel := context.WithTimeout(ctx, 50*time.Millisecond)
	defer cancel()
	_, err = UserByID(short, db, 1)
	fmt.Println("second query:", err)
	stats := db.Stats()
	fmt.Println("in use:", stats.InUse, "waited:", stats.WaitCount)

	rows.Close()
	fmt.Println(UserByID(ctx, db, 1))
	return nil
}

func timeouts(ctx context.Context, db *sql.DB) error {
	fmt.Println("\n== 8. a query that takes too long ==")
	short, cancel := context.WithTimeout(ctx, 50*time.Millisecond)
	defer cancel()
	var n int
	err := db.QueryRowContext(short,
		"WITH RECURSIVE c(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM c) SELECT count(*) FROM c").Scan(&n)
	fmt.Println(err)
	return nil
}

func inMemory(ctx context.Context) error {
	fmt.Println("\n== 9. every connection has its own memory ==")
	db, err := sql.Open("sqlite", ":memory:")
	if err != nil {
		return err
	}
	defer db.Close()
	first, err := db.Conn(ctx) // take one connection out of the pool
	if err != nil {
		return err
	}
	defer first.Close()
	if _, err := first.ExecContext(ctx, "CREATE TABLE notes (text TEXT)"); err != nil {
		return err
	}
	_, err = db.ExecContext(ctx, "INSERT INTO notes VALUES ('hello')") // a second connection
	fmt.Println(err)
	return nil
}
