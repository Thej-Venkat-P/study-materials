"""Small, deterministic datasets used across lessons.

shop_db()  — the "shop" database used by the databases track (SQL lessons and assignments).
             Every call returns a *fresh in-memory* SQLite database, so lessons can modify
             data freely without affecting other lessons. The data is hand-made and small enough
             to read in full, with deliberate edge cases:

             - customers 7 and 8 never ordered            (anti-joins, LEFT JOIN NULLs)
             - product 12 (Phone Case) was never ordered  (anti-joins)
             - product 11 (Gift Card) has no category     (NULL keys, the NOT IN trap)
             - category 8 (Toys) has no products          (FULL/RIGHT joins)
             - categories and employees form hierarchies  (self-joins, recursive CTEs)
             - order 103 was paid in two instalments      (row multiplication / double counting)
             - order 105 was cancelled, 109 is pending    (filters, unpaid orders)
"""

from __future__ import annotations

import sqlite3
from pathlib import Path

SHOP_SCHEMA = """
CREATE TABLE categories (
    category_id INTEGER PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    parent_id   INTEGER REFERENCES categories(category_id)
);
CREATE TABLE products (
    product_id  INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    category_id INTEGER REFERENCES categories(category_id),
    price       REAL NOT NULL CHECK (price > 0)
);
CREATE TABLE customers (
    customer_id INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    email       TEXT NOT NULL UNIQUE,
    city        TEXT NOT NULL,
    signup_date TEXT NOT NULL
);
CREATE TABLE employees (
    employee_id INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    title       TEXT NOT NULL,
    manager_id  INTEGER REFERENCES employees(employee_id)
);
CREATE TABLE orders (
    order_id    INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL REFERENCES customers(customer_id),
    employee_id INTEGER REFERENCES employees(employee_id),
    order_date  TEXT NOT NULL,
    status      TEXT NOT NULL CHECK (status IN ('pending', 'shipped', 'delivered', 'cancelled'))
);
CREATE TABLE order_items (
    order_id    INTEGER NOT NULL REFERENCES orders(order_id),
    product_id  INTEGER NOT NULL REFERENCES products(product_id),
    quantity    INTEGER NOT NULL CHECK (quantity > 0),
    unit_price  REAL NOT NULL,
    PRIMARY KEY (order_id, product_id)
);
CREATE TABLE payments (
    payment_id  INTEGER PRIMARY KEY,
    order_id    INTEGER NOT NULL REFERENCES orders(order_id),
    amount      REAL NOT NULL CHECK (amount > 0),
    paid_date   TEXT NOT NULL,
    method      TEXT NOT NULL
);
CREATE TABLE reviews (
    review_id   INTEGER PRIMARY KEY,
    product_id  INTEGER NOT NULL REFERENCES products(product_id),
    customer_id INTEGER NOT NULL REFERENCES customers(customer_id),
    rating      INTEGER NOT NULL CHECK (rating BETWEEN 1 AND 5),
    review_date TEXT NOT NULL
);
"""

SHOP_DATA: dict[str, list[tuple]] = {
    "categories": [
        (1, "Electronics", None), (2, "Phones", 1), (3, "Laptops", 1),
        (4, "Home", None), (5, "Kitchen", 4), (6, "Furniture", 4),
        (7, "Books", None), (8, "Toys", None),
    ],
    "products": [
        (1, "Pixel Phone", 2, 699.0), (2, "Galaxy Phone", 2, 799.0),
        (3, "ThinkPad Laptop", 3, 1299.0), (4, "MacBook Laptop", 3, 1499.0),
        (5, "Chef Knife", 5, 89.0), (6, "Coffee Maker", 5, 129.0),
        (7, "Desk Chair", 6, 249.0), (8, "Bookshelf", 6, 179.0),
        (9, "Python Crash Course", 7, 39.0), (10, "Designing Data-Intensive Applications", 7, 45.0),
        (11, "Gift Card", None, 50.0), (12, "Phone Case", 2, 19.0),
    ],
    "customers": [
        (1, "Asha Rao", "asha@example.com", "Bengaluru", "2025-01-15"),
        (2, "Ben Carter", "ben@example.com", "London", "2025-02-03"),
        (3, "Chen Wei", "chen@example.com", "Singapore", "2025-02-20"),
        (4, "Diego Lopez", "diego@example.com", "Madrid", "2025-03-11"),
        (5, "Emma Schmidt", "emma@example.com", "Berlin", "2025-04-02"),
        (6, "Farah Khan", "farah@example.com", "Bengaluru", "2025-05-19"),
        (7, "George Brown", "george@example.com", "London", "2025-06-07"),
        (8, "Hana Sato", "hana@example.com", "Tokyo", "2025-07-23"),
    ],
    "employees": [
        (1, "Maya Iyer", "CEO", None),
        (2, "Tom Hughes", "Head of Sales", 1),
        (3, "Lina Park", "Sales Rep", 2),
        (4, "Omar Haddad", "Sales Rep", 2),
        (5, "Rita Gomez", "Head of Support", 1),
        (6, "Sam Lee", "Support Agent", 5),
    ],
    "orders": [
        (101, 1, 3, "2025-03-02", "delivered"), (102, 1, 4, "2025-04-18", "delivered"),
        (103, 2, 3, "2025-04-20", "delivered"), (104, 3, None, "2025-05-05", "delivered"),
        (105, 3, 4, "2025-06-12", "cancelled"), (106, 4, 3, "2025-07-01", "delivered"),
        (107, 5, None, "2025-07-15", "shipped"), (108, 6, 4, "2025-08-09", "delivered"),
        (109, 2, 4, "2025-09-21", "pending"), (110, 1, None, "2025-10-03", "delivered"),
    ],
    "order_items": [
        (101, 1, 1, 699.0), (101, 9, 1, 39.0),
        (102, 5, 1, 89.0), (102, 6, 1, 129.0),
        (103, 3, 1, 1299.0),
        (104, 10, 2, 45.0), (104, 9, 1, 39.0),
        (105, 4, 1, 1499.0),
        (106, 7, 2, 249.0), (106, 8, 1, 179.0),
        (107, 2, 1, 799.0), (107, 11, 1, 50.0),
        (108, 6, 1, 129.0),
        (109, 1, 1, 699.0), (109, 10, 1, 45.0),
        (110, 11, 2, 50.0),
    ],
    "payments": [
        (1, 101, 738.0, "2025-03-02", "card"), (2, 102, 218.0, "2025-04-18", "upi"),
        (3, 103, 649.5, "2025-04-20", "card"), (4, 103, 649.5, "2025-05-20", "card"),
        (5, 104, 129.0, "2025-05-05", "paypal"), (6, 106, 677.0, "2025-07-01", "card"),
        (7, 107, 849.0, "2025-07-15", "card"), (8, 108, 129.0, "2025-08-09", "upi"),
        (9, 110, 100.0, "2025-10-03", "card"),
    ],
    "reviews": [
        (1, 1, 1, 5, "2025-03-10"), (2, 9, 1, 4, "2025-03-12"), (3, 3, 2, 5, "2025-05-01"),
        (4, 10, 3, 5, "2025-05-15"), (5, 7, 4, 3, "2025-07-10"), (6, 6, 6, 4, "2025-08-20"),
        (7, 6, 1, 5, "2025-04-25"),
    ],
}


def shop_db(path: str | Path = ":memory:") -> sqlite3.Connection:
    """Create the shop database and return an open connection (foreign keys enforced).

    The default is a fresh in-memory database. Pass a file path to write a ``.db`` file
    (an existing file at that path is replaced).
    """
    if str(path) != ":memory:":
        Path(path).unlink(missing_ok=True)
    conn = sqlite3.connect(str(path))
    conn.execute("PRAGMA foreign_keys = ON")
    conn.executescript(SHOP_SCHEMA)
    for table, rows in SHOP_DATA.items():
        marks = ", ".join("?" * len(rows[0]))
        conn.executemany(f"INSERT INTO {table} VALUES ({marks})", rows)
    conn.commit()
    return conn
