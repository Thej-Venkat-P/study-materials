"""Run SQL against SQLite from notebooks and get pandas DataFrames back.

Usage:

    from studykit.sql import connect, run_sql, check_query
    conn = connect("data/shop.db")
    run_sql(conn, "SELECT * FROM customers LIMIT 5")
"""

from __future__ import annotations

import sqlite3
from pathlib import Path

import pandas as pd

from .exercises import Result


def connect(path: str | Path = ":memory:", *, read_only: bool = False) -> sqlite3.Connection:
    """Open a SQLite database with foreign keys enforced.

    ``read_only=True`` opens an existing file without allowing changes (good for assignments).
    """
    if read_only and str(path) != ":memory:":
        uri = f"file:{Path(path).resolve().as_posix()}?mode=ro"
        conn = sqlite3.connect(uri, uri=True)
    else:
        conn = sqlite3.connect(str(path))
    conn.execute("PRAGMA foreign_keys = ON")
    return conn


def run_sql(conn: sqlite3.Connection, query: str, params: tuple | dict | None = None) -> pd.DataFrame | None:
    """Run one SQL statement.

    Statements that return rows (SELECT, WITH ..., PRAGMA ...) give back a DataFrame.
    Other statements (INSERT, UPDATE, CREATE ...) are committed and return None.
    """
    cur = conn.execute(query, params or ())
    if cur.description is None:
        conn.commit()
        return None
    columns = [d[0] for d in cur.description]
    return pd.DataFrame(cur.fetchall(), columns=columns)


def run_script(conn: sqlite3.Connection, script: str) -> None:
    """Run several statements separated by semicolons (e.g. a schema file) and commit."""
    conn.executescript(script)
    conn.commit()


def tables(conn: sqlite3.Connection) -> list[str]:
    """Names of the user tables in the database."""
    rows = conn.execute("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
    return [r[0] for r in rows]


def schema(conn: sqlite3.Connection, table: str) -> pd.DataFrame:
    """Columns of a table: name, type, NOT NULL, default and primary-key position."""
    df = run_sql(conn, f"PRAGMA table_info({table})")
    assert df is not None
    return df[["name", "type", "notnull", "dflt_value", "pk"]]


def _normalise(df: pd.DataFrame, ordered: bool) -> pd.DataFrame:
    out = df.copy()
    for col in out.columns:
        # SQLite mixes integer and real results freely (e.g. COALESCE(x, 0) is an integer),
        # so compare every numeric column as a rounded float: 5 and 5.0 count as equal.
        if pd.api.types.is_numeric_dtype(out[col]) and not pd.api.types.is_bool_dtype(out[col]):
            out[col] = out[col].astype(float).round(6)
    out = out.astype(object).where(out.notna(), None)
    if not ordered:
        out = out.sort_values(by=list(out.columns), key=lambda s: s.map(repr)).reset_index(drop=True)
    return out.reset_index(drop=True)


def check_query(
    conn: sqlite3.Connection,
    query: str,
    expected: pd.DataFrame,
    *,
    ordered: bool = False,
    name: str = "query",
) -> Result:
    """Compare the result of ``query`` with ``expected`` and print friendly feedback.

    Never raises, so "Run All" always completes. Column names must match (any order);
    rows are compared as a multiset unless ``ordered=True``; floats compared to 6 decimals.
    Returns True when the result matches.
    """
    text = "\n".join(line for line in query.strip().splitlines() if not line.strip().startswith("--")).strip()
    if not text:
        print(f"… {name}: not attempted yet — write your SQL in the string above.")
        return Result(False)
    try:
        got = run_sql(conn, query)
    except sqlite3.Error as exc:
        print(f"✗ {name}: SQL error — {exc}")
        return Result(False)
    if got is None:
        print(f"✗ {name}: the statement returned no rows/columns (did you write a SELECT?)")
        return Result(False)
    if sorted(got.columns) != sorted(expected.columns):
        print(f"✗ {name}: columns differ.\n   expected: {list(expected.columns)}\n   got:      {list(got.columns)}")
        return Result(False)
    got = got[list(expected.columns)]
    a, b = _normalise(got, ordered), _normalise(expected, ordered)
    if len(a) != len(b):
        print(f"✗ {name}: expected {len(b)} rows, got {len(a)}.")
        return Result(False)
    if a.equals(b):
        print(f"✓ {name}: correct ({len(b)} rows).")
        return Result(True)
    diff = (a != b).any(axis=1)
    first = int(diff.idxmax())
    print(f"✗ {name}: same number of rows, but values differ (first difference at sorted row {first}).")
    print("   expected:", b.iloc[first].to_dict())
    print("   got:     ", a.iloc[first].to_dict())
    if ordered:
        print("   (this task checks row ORDER too — look at your ORDER BY)")
    return Result(False)


def check_statement(
    conn: sqlite3.Connection,
    statement: str,
    verify_query: str,
    expected: pd.DataFrame,
    *,
    ordered: bool = False,
    name: str = "statement",
) -> Result:
    """Check an exercise whose answer CHANGES data or schema (INSERT/UPDATE/DELETE/CREATE/…).

    Runs ``statement`` (one or more SQL statements) on ``conn``, then compares the result of
    ``verify_query`` with ``expected`` exactly like :func:`check_query`. Never raises. A statement
    that is empty or only comments counts as "not attempted" and nothing is executed.

    Give each exercise its own fresh connection, so that a wrong attempt cannot spoil later cells::

        conn_ex = shop_db()
        query = "INSERT INTO products (id, name, price) VALUES (99, 'ruler', 2.0);"
        check_statement(conn_ex, query, "SELECT name, price FROM products WHERE id = 99", expected)
    """
    text = "\n".join(line for line in statement.strip().splitlines() if not line.strip().startswith("--")).strip()
    if not text:
        print(f"… {name}: not attempted yet — write your SQL in the string above.")
        return Result(False)
    try:
        conn.executescript(statement)
        conn.commit()
    except sqlite3.Error as exc:
        print(f"✗ {name}: SQL error — {exc}")
        return Result(False)
    return check_query(conn, verify_query, expected, ordered=ordered, name=name)
