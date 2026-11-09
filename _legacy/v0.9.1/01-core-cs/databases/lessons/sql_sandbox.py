"""kb_id: cs-db-sql-sandbox | version: 5.0 | status: active | added: 2026-07-20
Shared SQLite sandbox for database modules.
"""
import sqlite3

def connect(db_path=":memory:"):
    conn = sqlite3.connect(db_path)
    conn.row_factory = sqlite3.Row
    return conn

def bootstrap(conn):
    conn.executescript("""
    DROP TABLE IF EXISTS order_items;
    DROP TABLE IF EXISTS orders;
    DROP TABLE IF EXISTS products;
    DROP TABLE IF EXISTS customers;
    CREATE TABLE customers (
      customer_id INTEGER PRIMARY KEY,
      name TEXT NOT NULL,
      email TEXT UNIQUE,
      country TEXT,
      created_at TEXT
    );
    CREATE TABLE products (
      product_id INTEGER PRIMARY KEY,
      name TEXT NOT NULL,
      category TEXT,
      price REAL NOT NULL
    );
    CREATE TABLE orders (
      order_id INTEGER PRIMARY KEY,
      customer_id INTEGER NOT NULL REFERENCES customers(customer_id),
      order_date TEXT NOT NULL,
      status TEXT NOT NULL
    );
    CREATE TABLE order_items (
      order_id INTEGER NOT NULL REFERENCES orders(order_id),
      product_id INTEGER NOT NULL REFERENCES products(product_id),
      qty INTEGER NOT NULL,
      unit_price REAL NOT NULL,
      PRIMARY KEY (order_id, product_id)
    );
    INSERT INTO customers VALUES
      (1,'Ada Lovelace','ada@ex.com','UK','2024-01-10'),
      (2,'Alan Turing','alan@ex.com','UK','2024-02-01'),
      (3,'Grace Hopper','grace@ex.com','US','2024-02-15'),
      (4,'Edsger Dijkstra','edsger@ex.com','NL','2024-03-01'),
      (5,'No Orders Yet','newbie@ex.com','US','2024-05-01');
    INSERT INTO products VALUES
      (101,'Laptop','Electronics',1200),
      (102,'Mouse','Electronics',25),
      (103,'Desk','Furniture',300),
      (104,'Chair','Furniture',150),
      (105,'Notebook','Stationery',5);
    INSERT INTO orders VALUES
      (1001,1,'2024-06-01','shipped'),
      (1002,1,'2024-06-20','shipped'),
      (1003,2,'2024-06-18','cancelled'),
      (1004,3,'2024-07-01','shipped'),
      (1005,3,'2024-07-04','pending'),
      (1006,4,'2024-07-10','shipped');
    INSERT INTO order_items VALUES
      (1001,101,1,1200),(1001,102,2,25),
      (1002,105,10,5),
      (1003,103,1,300),
      (1004,104,2,150),(1004,105,5,5),
      (1005,101,1,1100),
      (1006,102,4,25),(1006,105,20,4.5);
    """)
    conn.commit()
    return conn
