-- SQL practice drills (run in Adminer / psql against the study DB)
-- kb_id: docker-sql-drills | version: 1.0 | status: active | added: 2026-07-19

-- 1) Basics
SELECT category, COUNT(*) AS n, AVG(price) AS avg_price
FROM products
GROUP BY category
ORDER BY n DESC;

-- 2) Customers with no orders (anti-join)
SELECT c.*
FROM customers c
LEFT JOIN orders o ON o.customer_id = c.customer_id
WHERE o.order_id IS NULL;

-- 3) Revenue by country (shipped only)
SELECT c.country, SUM(oi.qty * oi.unit_price) AS revenue
FROM customers c
JOIN orders o ON o.customer_id = c.customer_id
JOIN order_items oi ON oi.order_id = o.order_id
WHERE o.status = 'shipped'
GROUP BY c.country
ORDER BY revenue DESC;

-- 4) Running revenue per customer (window)
SELECT c.name, vt.order_date, vt.order_total,
       SUM(vt.order_total) OVER (
         PARTITION BY vt.customer_id
         ORDER BY vt.order_date
       ) AS running_revenue
FROM v_order_totals vt
JOIN customers c ON c.customer_id = vt.customer_id
WHERE vt.status = 'shipped'
ORDER BY c.name, vt.order_date;

-- 5) Top order per customer
WITH ranked AS (
  SELECT vt.*,
         ROW_NUMBER() OVER (
           PARTITION BY customer_id
           ORDER BY order_total DESC
         ) AS rn
  FROM v_order_totals vt
  WHERE status = 'shipped'
)
SELECT c.name, r.order_id, r.order_total
FROM ranked r
JOIN customers c ON c.customer_id = r.customer_id
WHERE rn = 1;
