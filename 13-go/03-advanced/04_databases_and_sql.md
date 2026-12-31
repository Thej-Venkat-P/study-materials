# Databases and SQL — queries, transactions and a pool that doesn't run dry

**13 · Go › Advanced · Lesson 04** · ~80 min · Level: Core · Prerequisites: [Errors, defer and panic](../01-basics/08_errors_defer_and_panic.md), [Select, context and concurrency patterns](../02-intermediate/04_select_context_and_concurrency_patterns.md), [Modifying data and DDL](../../02-core-cs/01-databases/08_modifying_data_and_ddl.ipynb), [Transactions and concurrency](../../02-core-cs/01-databases/11_transactions_and_concurrency.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/a04...`, its tests: `go test ./examples/a04...`. It uses SQLite in a temporary folder, so there's nothing to set up.
> **Check your exercises:** `go test ./exercises/a04...`, one exercise only: `go test ./exercises/a04... -run TestWithTx` · solutions in `code/solutions/a04_databases_and_sql/`
> **Go version used for all output and error messages:** go1.27.5 with `modernc.org/sqlite` 1.64.0, December 2026.

## What you'll learn

- Open a database with `database/sql`, and say what an `sql.DB` really is.
- Read one row and many rows without losing an error or a connection.
- Handle `NULL` with `sql.Null[T]`.
- Show an SQL injection on a small table, stop it with placeholders, and keep it out with a test.
- Write a transaction that can't be forgotten halfway.
- Set the limits of the pool, and find a connection that nobody gave back.
- Test database code without a database server.

## Big picture

Go's standard library contains the package `database/sql`, but no database and no driver. The package defines **how** a program talks to a relational database. The driver, a separate module, translates that for PostgreSQL, MySQL or SQLite. It's like a power socket: the shape is fixed, and it doesn't matter to the lamp which power station is behind it.

The price of the common shape: `database/sql` knows rows and values, not objects. You write SQL yourself, and you copy the columns into variables yourself. It feels like Python's `sqlite3`, not like SQLAlchemy. Many Go teams stay with that, on purpose: the SQL in the code is the SQL that runs.

| | Python | Rust | Go |
|---|---|---|---|
| Common interface | DB-API (a convention, PEP 249) | none; `sqlx` covers several databases | `database/sql` |
| In the standard library | `sqlite3` | nothing | the interface, no driver |
| Pool of connections | SQLAlchemy, `psycopg_pool` | `sqlx::Pool` | built into `sql.DB` |
| Objects from tables | SQLAlchemy ORM | `diesel`, `sea-orm` | GORM, or generated code with `sqlc` |

The driver of this lesson, `modernc.org/sqlite`, is SQLite translated from C to Go. So it needs no C compiler.

## 1. Open and write

```go
import (
	// ...
	_ "modernc.org/sqlite" // registers the driver under the name "sqlite"
)
```

```go
db, err := sql.Open("sqlite", path+"?_pragma=busy_timeout(5000)&_pragma=journal_mode(WAL)")
if err != nil {
	return nil, err
}
if _, err := db.ExecContext(ctx, schema); err != nil { // the first real connection
	db.Close()
	return nil, fmt.Errorf("create tables: %w", err)
}
return db, nil
```

**What just happened:** the import with `_` uses no name from the package. It only runs its `init` function, which registers the driver. The first argument of `sql.Open` is that name, the second depends on the driver.

`sql.Open` **doesn't connect**. With a wrong password or address, you'd get no error here. The first query, or `db.PingContext(ctx)`, really connects.

And `db` isn't a connection. It's a **pool** of connections, and safe for many goroutines. So create one `sql.DB` when the program starts, pass it on, and close it at the end. Don't open one per request.

`ExecContext` is for statements without rows as a result:

```go
res, err := db.ExecContext(ctx,
	"INSERT INTO users (name, email, city) VALUES (?, ?, ?)", "Ada", "ada@example.com", "London")
if err != nil {
	return err
}
id, _ := res.LastInsertId()
fmt.Println("new id:", id)
```

```text
new id: 1
changed rows: 2
```

**What just happened:** the question marks are **placeholders**, and the values follow as arguments. SQLite and MySQL write `?`, PostgreSQL writes `$1`, `$2`. The second line comes from an `UPDATE` and `res.RowsAffected()`. Not every database knows both numbers. For PostgreSQL, you write `INSERT … RETURNING id` and read the ID like a row.

Each method exists twice, for example `Exec` and `ExecContext`. Use the one with the context.

## 2. One row

```go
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
```

```text
{1 Ada Paris} <nil>
{0  } user 99: not found
```

**What just happened:** `Scan` copies the columns into variables, in the order of the `SELECT`. That's why it gets pointers. `QueryRow` itself returns no error. It waits until `Scan`.

No row is an error in Go, `sql.ErrNoRows`. For the caller it's usually a normal answer ("404"), and it shouldn't have to know about SQL. So the function translates it into an error of its own.

Always write the columns out. With `SELECT *`, a new column in the table breaks every `Scan`.

## 3. Many rows

```go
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
```

```text
[{1 Ada Paris} {3 Linus Paris}] <nil>
```

**What just happened:** `rows` is a window onto the result. The rows arrive while you read, so a million of them don't have to fit into memory. There are three errors to check, and the third is forgotten most often:

1. The query itself failed.
2. A value doesn't fit the variable (`Scan`).
3. The loop ended **early**. `rows.Next()` returns `false` at the end, but also when the connection breaks. Only `rows.Err()` tells the difference. Without it you'd take half a list for the whole one.

`rows.Close()` gives the connection back. When `Next` has reached the end, this happens by itself. But at the `return` in the middle of the loop, only the `defer` helps. Section 7 shows what happens without it.

## 4. `NULL`

A Go `string` can't be `NULL`:

```text
sql: Scan error on column index 0, name "email": converting NULL to string is unsupported
Ada: "ada@example.com" valid=true
Grace: "" valid=false
```

```go
var email sql.Null[string] // since Go 1.22
if err := db.QueryRowContext(ctx, query, name).Scan(&email); err != nil {
	return err
}
fmt.Printf("%s: %q valid=%t\n", name, email.V, email.Valid)
```

**What just happened:** the first line is what a normal `string` gives you. `sql.Null[T]` has two fields: the value `V`, and `Valid`, which is false for `NULL`. In older code you'll see `sql.NullString` and `sql.NullInt64`, which do the same. A pointer works too: `var email *string` becomes `nil`.

If your program makes no difference between "no address" and "empty address", let the database answer: `SELECT coalesce(email, '')`. Better still, declare the column `NOT NULL`.

## 5. SQL injection

This is a login on our toy table with three users. It puts the input into the text of the statement:

```go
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
```

Somebody types `x' OR '1'='1` as the address:

```text
statement from the input: 3 rows match <nil>
with placeholders:        0 rows match <nil>
```

**What just happened:** in the first version, the quote of the input ended the text, and the rest became part of the **statement**: `… AND email = 'x' OR '1'='1'`. That's true for every row. In the second version, the database gets statement and values separately. The input stays a value, whatever is in it. Nobody has this strange address, so 0 rows match. It also works for `O'Neill`, with whom the first version simply breaks.

The rule has no exceptions: **values always go through placeholders.** Checking the input or removing quotes isn't a replacement.

One thing can't be a placeholder: names of tables and columns, for example in `ORDER BY`. For those, compare the input with a list of allowed names (exercise 3).

Keep the hole closed with a test:

```go
for _, input := range []string{"x' OR '1'='1", "' --", "ada@example.com' --", "O'Neill"} {
	n, err := login(t.Context(), db, "Ada", input)
	if err != nil || n != 0 {
		t.Errorf("login with %q: %d rows, %v, want 0 rows", input, n, err)
	}
}
```

More about this attack and its relatives is in [Injection](../../12-cybersecurity/03-web-application-security/02_injection.ipynb).

## 6. Transactions

Moving money takes two changes. Either both happen, or neither:

```go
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
```

Three transfers. At the start, Ada has 1,000 cents and Grace 500:

```text
<nil> | ada=700 grace=800
account ada: constraint failed: CHECK constraint failed: cents >= 0 (275) | ada=700 grace=800
account nobody: not found | ada=700 grace=800
```

**What just happened:** the second transfer first gave Grace 5,000 cents. Then Ada's balance would have dropped below 0, and the rule `CHECK (cents >= 0)` in the table refused. The function returned, the `defer` rolled back, and Grace's money was gone again. In the third case the `UPDATE` found no row. That's no error for the database, so the function checks the number itself.

`defer tx.Rollback()` right after `BeginTx` is the pattern to remember. It covers every `return` and every panic. After a successful `Commit`, it does nothing except return `sql.ErrTxDone`, which nobody looks at.

- Inside, use **`tx`**, never `db`. `db.ExecContext` would take another connection, outside the transaction.
- Return the error of `Commit`. Only a successful `Commit` means that the data is stored.
- Keep it short. A transaction holds a connection and locks. Don't call another service in the middle.
- Let the database calculate: `cents = cents + ?`. If you read the balance, calculate in Go and write it back, two transfers at the same time can overwrite each other. The options for isolation are in [Transactions and concurrency](../../02-core-cs/01-databases/11_transactions_and_concurrency.md).

## 7. The pool

```mermaid
flowchart LR
    G1["goroutine 1"] --> P["sql.DB<br/>the pool"]
    G2["goroutine 2"] --> P
    G3["goroutine 3<br/>waits"] -.-> P
    P --> C1["connection A<br/>in use"]
    P --> C2["connection B<br/>in use"]
    C1 --> D["database"]
    C2 --> D
```

Each query takes a connection from the pool and gives it back afterwards. If none is free, the pool opens a new one, up to the limit. After that, queries wait. The default is **no limit**. With 5,000 requests at once, you'd get up to 5,000 connections, and PostgreSQL normally allows 100. So set the numbers:

| Method | Default | Good start |
|---|---|---|
| `SetMaxOpenConns(n)` | 0, no limit | 10 to 25 per process, together below the limit of the server |
| `SetMaxIdleConns(n)` | 2 | the same number, or connections are opened and closed all the time |
| `SetConnMaxLifetime(d)` | forever | some minutes, so that a restarted server or load balancer gets new connections |
| `SetConnMaxIdleTime(d)` | forever | a few minutes |

Now a mistake. The pool has one connection, and somebody reads one row and forgets `Close`:

```go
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
```

```text
second query: user 1: context deadline exceeded
in use: 1 waited: 1
{1 Ada Paris} <nil>
```

**What just happened:** the second query never reached the database. It waited for a connection until its time was up. Without the timeout it would still be waiting. The third line comes after `rows.Close()`, and then all is well.

With 25 connections the same mistake takes longer to show. The service runs for hours, then every query hangs, while the database has nothing to do. `db.Stats()` tells you: `InUse` stands at the maximum, and `WaitCount` rises. Export both as metrics.

## 8. Time limits

A query without an end, stopped after 50 ms:

```go
short, cancel := context.WithTimeout(ctx, 50*time.Millisecond)
defer cancel()
var n int
err := db.QueryRowContext(short,
	"WITH RECURSIVE c(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM c) SELECT count(*) FROM c").Scan(&n)
fmt.Println(err)
```

```text
context deadline exceeded
```

**What just happened:** the driver saw the end of the context and interrupted the query. In a web service, pass on `r.Context()`, usually with a shorter timeout. If the client leaves, the query ends, too. A transaction that was started with `BeginTx(ctx, …)` is rolled back when its context ends.

The context must live until you've read the **rows**. If you cancel it right after `QueryContext`, the loop ends early, and `rows.Err()` reports `context canceled`.

## 9. Many small writes

The benchmark in the example writes 200 rows in three ways (medians of seven runs, 31 December 2026, on the author's machine, SQLite on a local SSD):

| 200 × `INSERT` | Time |
|---|---|
| each one on its own | 58 ms |
| all in one transaction | 1.5 ms |
| in one transaction, with a prepared statement | 0.7 ms |

**What this means:** without `BeginTx`, every statement is a transaction of its own, and the database has to bring each one safely to the disk. One transaction does that once. With a server in the network, the gap is of a similar kind, because every statement also costs a round trip.

A **prepared statement** is parsed once and run many times. From the benchmark:

```go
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
```

It pays off in loops. For single queries you don't need it. For protection against injection you don't need it either, because placeholders in `QueryContext` do the same. A third way is one `INSERT` with many rows. You build that in exercise 5.

## 10. Tests and migrations

**Tests.** SQLite in `t.TempDir()` gives each test its own fresh database in a few milliseconds. The example's tests do so. If you run PostgreSQL in production, also test against a real PostgreSQL (in a container), because the dialects differ. And logic that only **uses** stored data gets a small interface, with a map as the fake.

A trap with SQLite in memory:

```go
db, err := sql.Open("sqlite", ":memory:")
// ...
first, err := db.Conn(ctx) // take one connection out of the pool
// ...
if _, err := first.ExecContext(ctx, "CREATE TABLE notes (text TEXT)"); err != nil {
	return err
}
_, err = db.ExecContext(ctx, "INSERT INTO notes VALUES ('hello')") // a second connection
fmt.Println(err)
```

```text
SQL logic error: no such table: notes (1)
```

**What just happened:** with `:memory:`, each **connection** has its own empty database. The pool opened a second one, and the table wasn't there. Such a test fails only now and then, when two queries overlap. Use a file, or `SetMaxOpenConns(1)`.

**Migrations.** The tables change with the program. So keep every change as a numbered SQL file in the repository (`001_users.sql`, `002_add_city.sql`), and let a table in the database note which ones have run. At the start or in the deployment, a tool runs only the missing ones, in order, and each in a transaction if the database allows that. Never change a file that has already run somewhere. Write a new one. Well-known tools are `goose` and `golang-migrate`. With `embed` ([lesson 06](06_reflection_code_generation_and_cgo.md)), the files travel inside your binary.

## From Python and Rust

| Task | Python `sqlite3` | Rust `sqlx` | Go |
|---|---|---|---|
| open | `sqlite3.connect(path)`, one connection | `SqlitePool::connect(url).await` | `sql.Open(…)`, a pool, connects later |
| write | `con.execute(sql, (a, b))` | `query(sql).bind(a).execute(&pool)` | `db.ExecContext(ctx, sql, a, b)` |
| one row | `.fetchone()`, `None` if missing | `.fetch_optional(&pool)`, an `Option` | `QueryRowContext(…).Scan(…)`, `sql.ErrNoRows` |
| many rows | `for row in con.execute(sql)` | `.fetch_all`, or a stream | `rows.Next()`, `Scan`, `Err`, `Close` |
| row to struct | `row_factory` | `query_as::<_, User>` | `Scan`, field by field |
| `NULL` | `None` | `Option<T>` | `sql.Null[T]` or a pointer |
| transaction | `with con:` | `pool.begin()`, rolled back on `Drop` | `BeginTx`, `defer tx.Rollback()` |
| SQL checked early | no | `query!` asks the database at compile time | no; `sqlc` generates checked code |

**The shift from Python.** `with con:` commits or rolls back for you, and a forgotten cursor is cleaned up by reference counting. In Go you write both yourself, with `defer`. SQLAlchemy users will miss the ORM at first. Libraries like that exist (GORM), but the usual middle way is `sqlc`: you write SQL in a file, and it generates the Go functions with the right types.

**The shift from Rust.** In `sqlx`, the row stream ends with its scope, and so does the transaction. `Option<T>` forces you to think about `NULL`. In Go a forgotten `Close` compiles, and a `NULL` in a `string` appears only when the first such row comes. So check these places in every review: `Close`, `Err`, `Rollback`, `NULL`.

## Visualize it

The failed transfer from section 6, step by step:

```mermaid
sequenceDiagram
    participant T as Transfer
    participant P as pool (db)
    participant D as database
    T->>P: BeginTx
    P->>D: BEGIN
    Note over T,D: the transaction keeps this connection
    T->>D: grace + 5000
    D-->>T: 1 row changed
    T->>D: ada - 5000
    D-->>T: error, CHECK failed
    Note over T: return err
    T->>D: deferred ROLLBACK
    Note over D: grace is back at 800
    T->>P: the connection is free again
```

**Reading the diagram:** between `BEGIN` and `ROLLBACK`, everything runs over **one** connection, and nobody else can use it. That's why you need `tx` and not `db`, and why a slow transaction makes others wait. The `defer` does two jobs at once: it undoes the change, and it gives the connection back.

## Common mistakes

- **`rows.Err()` missing after the loop.** A broken connection looks like a short list. → Always check it, or return it.
- **`defer rows.Close()` before the error check.** If the query fails, `rows` is `nil`, and the program panics. → First `if err != nil`, then `defer`.
- **`db` instead of `tx` inside a transaction.** The change survives the rollback. With one connection, the program even hangs. → Pass only `tx` to helper functions.
- **`sql.Open` in each request.** Each time a new pool, and the old one is never closed. → One `sql.DB` for the whole program.
- **No limits for the pool.** → `SetMaxOpenConns` and `SetMaxIdleConns` at the start.
- **A query inside the loop over rows.** Each round needs a second connection, and 100 rows mean 100 queries (the *N+1 problem*). → A `JOIN`, or read all rows first.
- **`fmt.Sprintf` for values, "only for numbers".** Tomorrow somebody changes the type. → Placeholders.
- **Showing database errors to the user.** They contain names of tables and columns. → Log them, and answer with something general.

## Interview corner

**Q1. What is `sql.DB`?**

<details><summary>Answer</summary>

Not a connection but a pool of connections, safe for use by many goroutines. `sql.Open` only creates the pool. The first query or `Ping` connects. A program normally has one `sql.DB` per database for its whole life. Queries borrow a connection and give it back when the rows are closed or the transaction ends.
</details>

**Q2. What happens if you forget `rows.Close()`?**

<details><summary>Answer</summary>

If the loop reads all rows, nothing, because `Next` closes at the end. If the function leaves early, the connection stays marked as in use forever. With a limit on the pool, all queries hang after enough such cases. Without a limit, the number of connections rises until the server refuses. You see it in `db.Stats()` as a rising `InUse`. The cure is `defer rows.Close()` right after the error check.
</details>

**Q3. How do placeholders prevent SQL injection, and what can't they do?**

<details><summary>Answer</summary>

Statement and values reach the database separately (or the driver escapes the values correctly). So the input can never become part of the statement. They work only for values. Table names, column names and `ASC`/`DESC` can't be placeholders. For those, choose from a fixed list in the code.
</details>

**Q4. Why `defer tx.Rollback()`, although you call `Commit` at the end?**

<details><summary>Answer</summary>

It covers all other ways out: every early `return` and a panic. After a successful `Commit`, `Rollback` changes nothing and returns `sql.ErrTxDone`. Without it, a forgotten path leaves the transaction open, together with its locks and its connection.
</details>

**Q5. How do you choose the size of the pool?**

<details><summary>Answer</summary>

From the database backwards: its maximum number of connections, minus a reserve, divided by the number of processes. More connections than the database can work on at once don't make it faster. They only move the queue into the database. I'd start with 10 to 25, set the idle number to the same value, and watch `WaitCount` and `WaitDuration`. If queries wait although the database is idle, I'd first look for slow queries and lost connections, then raise the number.
</details>

**Q6. ORM, plain SQL or generated code?**

<details><summary>Answer</summary>

Plain `database/sql` has no dependencies and no surprises, but much repetition in `Scan`. An ORM such as GORM saves typing for simple operations, but hides the SQL, which makes slow queries harder to see. `sqlc` lies between them: you write real SQL, and the tool generates functions with types and reports mistakes at build time. For a service with many fixed queries, I'd take that. For three queries, plain `database/sql`.
</details>

## Exercises

Open `code/exercises/a04_databases_and_sql/exercises.go`. The tests bring their own small driver, `fakedb_test.go`. It answers every query with prepared rows and notes what your code does. You work with a real `*sql.DB`. The driver is worth a look: that's all it takes to fill the socket from the big picture.

### Exercise 1 — a list, or an error (easy)

`Names(ctx, db, city)` returns the sorted names of the users in a city, from the column `name` of the table `users`. If something goes wrong, also in the middle, the result is `nil` and the error. No connection may stay open.

<details><summary>Solution</summary>

```go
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
```
In one test the "connection" breaks after two rows. Without `rows.Err()`, the function would return two names and no error. Half a list that claims to be complete is worse than an error.
</details>

### Exercise 2 — missing or `NULL`? (easy)

`Email(ctx, db, id)` returns the address of a user. If there's no such user, the error is `ErrNotFound`. If the user has no address (`NULL`), the result is `""` without an error.

<details><summary>Solution</summary>

```go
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
```
"No row" and "a row with `NULL`" are two different answers. The third case, a broken connection, must not turn into `ErrNotFound`. Otherwise your service says "unknown user" while the database is down.
</details>

### Exercise 3 — close the hole (medium)

`SearchQuery(city, sortBy)` builds a statement, and both parameters come from the user. Make it safe. `sortBy` may be `"name"`, `"city"` or `""` (then sort by name). Everything else gives `ErrSort`.

<details><summary>Solution</summary>

```go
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
```
The city is a value, so it becomes a placeholder. The column is a name, and `ORDER BY ?` would sort by a constant text, which means not at all. So the input only **chooses** between texts that are written in the code. No character of it gets into the statement.
</details>

### Exercise 4 — never forget the rollback (medium)

`WithTx(ctx, db, f)` runs `f` in a transaction: `Commit` if `f` returns `nil`, `Rollback` after an error or a panic. The caller gets the error, or the panic.

<details><summary>Solution</summary>

```go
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
```
The `defer` also runs during a panic, and because there's no `recover`, the panic goes on afterwards. This is Python's `with con:` in ten lines, and most larger Go projects have a function like it. `Transfer` would only consist of its two updates.
</details>

### Exercise 5 — many rows per statement (medium)

`InsertNames(ctx, db, names, perStatement)` writes many names with few statements of the form `INSERT INTO users (name) VALUES (?), (?), (?)`. No statement may have more than `perStatement` names. Stop at the first error. For an empty list, do nothing. `db` is a small interface here, so the test needs no database at all.

<details><summary>Solution</summary>

```go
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
```
The statement is built from text, but only from question marks, never from input. Databases limit the number of placeholders per statement, so the parts are necessary. A `[]string` isn't a `[]any`, hence the loop that copies. If all names or none should be stored, the caller passes a `*sql.Tx`, because it fits the interface too.
</details>

## Recap

- `sql.DB` is a pool. Open it once, set its limits, share it.
- Values go through placeholders. Names of columns come from a fixed list.
- After `QueryContext`: check the error, `defer rows.Close()`, loop, `rows.Err()`.
- `sql.ErrNoRows` is a normal answer. Translate it into an error of your own.
- `NULL` needs `sql.Null[T]`, a pointer or `coalesce`.
- `defer tx.Rollback()` right after `BeginTx`, `tx` for everything in between, and the error of `Commit` counts.
- Every query gets a context with a time limit.
- Many small writes belong in one transaction.

## Go deeper

- [Avoiding SQL injection risk](https://go.dev/doc/database/sql-injection) — the official page, short and clear.
- [Managing connections](https://go.dev/doc/database/manage-connections) — the settings of the pool, one by one.
- [Executing transactions](https://go.dev/doc/database/execute-transactions) — the pattern with `defer`, and what to avoid inside.
- [Canceling in-progress operations](https://go.dev/doc/database/cancel-operations) — contexts and timeouts for queries.
- [Package database/sql](https://pkg.go.dev/database/sql) — all types; look at `DBStats` and `Conn`.
- [sqlc](https://docs.sqlc.dev/en/latest/) — generates typed Go functions from your SQL.
- [modernc.org/sqlite](https://pkg.go.dev/modernc.org/sqlite) — the driver of this lesson, with all options for the path.

**Next:** [lesson 05 — Services in production](05_services_in_production.md).
