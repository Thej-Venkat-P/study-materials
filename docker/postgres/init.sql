-- kb_id: docker-postgres-init | version: 1.0 | status: active | added: 2026-07-19
-- Seed schema matching 01-core-cs/databases/lessons/sql_sandbox.py for SQL practice.

CREATE TABLE IF NOT EXISTS customers (
  customer_id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  email TEXT UNIQUE,
  country TEXT,
  created_at DATE
);

CREATE TABLE IF NOT EXISTS products (
  product_id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  category TEXT,
  price NUMERIC(10, 2) NOT NULL
);

CREATE TABLE IF NOT EXISTS orders (
  order_id INTEGER PRIMARY KEY,
  customer_id INTEGER NOT NULL REFERENCES customers(customer_id),
  order_date DATE NOT NULL,
  status TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS order_items (
  order_id INTEGER NOT NULL REFERENCES orders(order_id),
  product_id INTEGER NOT NULL REFERENCES products(product_id),
  qty INTEGER NOT NULL,
  unit_price NUMERIC(10, 2) NOT NULL,
  PRIMARY KEY (order_id, product_id)
);

INSERT INTO customers (customer_id, name, email, country, created_at) VALUES
  (1, 'Ada Lovelace', 'ada@ex.com', 'UK', '2024-01-10'),
  (2, 'Alan Turing', 'alan@ex.com', 'UK', '2024-02-01'),
  (3, 'Grace Hopper', 'grace@ex.com', 'US', '2024-02-15'),
  (4, 'Edsger Dijkstra', 'edsger@ex.com', 'NL', '2024-03-01'),
  (5, 'No Orders Yet', 'newbie@ex.com', 'US', '2024-05-01')
ON CONFLICT DO NOTHING;

INSERT INTO products (product_id, name, category, price) VALUES
  (101, 'Laptop', 'Electronics', 1200),
  (102, 'Mouse', 'Electronics', 25),
  (103, 'Desk', 'Furniture', 300),
  (104, 'Chair', 'Furniture', 150),
  (105, 'Notebook', 'Stationery', 5)
ON CONFLICT DO NOTHING;

INSERT INTO orders (order_id, customer_id, order_date, status) VALUES
  (1001, 1, '2024-06-01', 'shipped'),
  (1002, 1, '2024-06-20', 'shipped'),
  (1003, 2, '2024-06-18', 'cancelled'),
  (1004, 3, '2024-07-01', 'shipped'),
  (1005, 3, '2024-07-04', 'pending'),
  (1006, 4, '2024-07-10', 'shipped')
ON CONFLICT DO NOTHING;

INSERT INTO order_items (order_id, product_id, qty, unit_price) VALUES
  (1001, 101, 1, 1200),
  (1001, 102, 2, 25),
  (1002, 105, 10, 5),
  (1003, 103, 1, 300),
  (1004, 104, 2, 150),
  (1004, 105, 5, 5),
  (1005, 101, 1, 1100),
  (1006, 102, 4, 25),
  (1006, 105, 20, 4.50)
ON CONFLICT DO NOTHING;

-- Handy view for practice
CREATE OR REPLACE VIEW v_order_totals AS
SELECT
  o.order_id,
  o.customer_id,
  o.order_date,
  o.status,
  SUM(oi.qty * oi.unit_price) AS order_total
FROM orders o
JOIN order_items oi ON oi.order_id = o.order_id
GROUP BY o.order_id, o.customer_id, o.order_date, o.status;
