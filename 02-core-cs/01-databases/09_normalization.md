# Normalization — organising tables so that each fact is stored once

**02 · Core CS › Databases · Lesson 09** · ~90 min · Level: Core · Prerequisites: [lesson 02 — Relational model and keys](02_relational_model_and_keys.ipynb), [lesson 05 — Joins](05_joins.ipynb), [lesson 08 — Modifying data and DDL](08_modifying_data_and_ddl.ipynb) · updated: 2026-11-12

> **Companion lab:** [`09_normalization_lab.ipynb`](09_normalization_lab.ipynb) — build a deliberately bad wide table in SQLite, trigger the three anomalies with real statements, test functional dependencies with queries, and decompose it step by step.

## What you'll learn

- Explain the **update, insert and delete anomalies** that make a badly designed table unreliable.
- Define a **functional dependency** (`A → B`), and find the candidate keys of a table from its dependencies.
- Recognise and repair violations of **1NF, 2NF, 3NF and BCNF**, one at a time, on a single messy table.
- Check that a decomposition is **lossless** and say when it does not preserve a dependency.
- Describe 4NF and 5NF (multi-valued and join dependencies) in one sentence each.
- Decide when to **denormalise on purpose**, and recognise star and snowflake schemas.

## Big picture

Imagine a shop that keeps every sale as one big row: order number, date, customer name, customer city, product name, product price, quantity. It looks convenient — everything in one place, no joins. Then Asha moves from Bengaluru to Mumbai. Her name and city are written on every row of every order she ever placed, so you must change all of them, and if you miss one, the database now claims she lives in two cities. That is the problem normalization solves.

**Normalization** is a method for splitting tables so that **every fact is stored in exactly one place**, and every other table refers to it by key. The rule of thumb worth memorising:

> *Each non-key column must depend on the key, the whole key, and nothing but the key — so help me Codd.*

(A joke from the database world, after Edgar Codd who invented the relational model.) The three phrases map onto the normal forms: "the key" → 1NF, "the whole key" → 2NF, "nothing but the key" → 3NF.

| | Few wide tables (denormalised) | Many narrow tables (normalised) |
|---|---|---|
| a fact like "Asha lives in Bengaluru" | repeated on many rows | stored once |
| updating it | many rows; easy to miss one | one row |
| reading an order with names | one table | joins ([lesson 05](05_joins.ipynb)) |
| risk | **inconsistent data** | slower, more complex reads |

The next figure is the whole lesson in one line. Each arrow removes one kind of bad dependency:

```mermaid
flowchart LR
    U["Unnormalised<br/>repeating groups"] --> F1["1NF<br/>atomic values, a key"]
    F1 --> F2["2NF<br/>no partial dependency"]
    F2 --> F3["3NF<br/>no transitive dependency"]
    F3 --> BC["BCNF<br/>every determinant is a key"]
    BC --> F4["4NF / 5NF<br/>multi-valued and join dependencies"]
```

## 1. The running example: one wide table

We will normalise a slice of the shop database. Four orders, flattened into a single table `sales_wide`, **one row per order line**:

| order_id | order_date | customer_id | customer_name | customer_city | product_id | product_name | product_price | qty |
|---|---|---|---|---|---|---|---|---|
| 101 | 2025-03-02 | 1 | Asha Rao | Bengaluru | 1 | Pixel Phone | 699 | 1 |
| 101 | 2025-03-02 | 1 | Asha Rao | Bengaluru | 9 | Python Crash Course | 39 | 1 |
| 102 | 2025-04-18 | 1 | Asha Rao | Bengaluru | 5 | Chef Knife | 89 | 1 |
| 102 | 2025-04-18 | 1 | Asha Rao | Bengaluru | 6 | Coffee Maker | 129 | 1 |
| 107 | 2025-07-15 | 5 | Emma Schmidt | Berlin | 2 | Galaxy Phone | 799 | 1 |
| 107 | 2025-07-15 | 5 | Emma Schmidt | Berlin | 11 | Gift Card | 50 | 1 |
| 108 | 2025-08-09 | 6 | Farah Khan | Bengaluru | 6 | Coffee Maker | 129 | 1 |

Read it with a critical eye. "Asha Rao / Bengaluru" appears four times; "Coffee Maker / 129" twice; the order date is repeated for every line of an order. Each copy is a chance for the copies to disagree.

## 2. The three anomalies

A table is badly designed when ordinary operations misbehave. Textbooks name three **anomalies**:

- **Update anomaly.** Asha moves to Mumbai. To record it you must update four rows. Update three and the table says she lives in two cities — and nothing in the database can tell which is true.
- **Insert anomaly.** George Brown signs up (customer 7) but has not ordered anything. There is nowhere to put him: the table's key is *(order_id, product_id)*, and a row without an order has no key. You would have to invent a fake order, or wait.
- **Delete anomaly.** Order 107 is cancelled and its lines are deleted. Emma Schmidt and the Galaxy Phone existed **only** in those two rows, so deleting the order also erases the only record that customer 5 and product 2 exist.

All three have one cause: **the table mixes several kinds of fact** (orders, customers, products) and stores them together in rows whose key identifies only one of them. The lab reproduces each anomaly with real SQL on the full table.

## 3. Functional dependencies

To fix this systematically we need a precise word for "this column is determined by that column".

> **Functional dependency (FD):** `X → Y` means that whenever two rows have the same value of `X`, they also have the same value of `Y`. We say `X` **determines** `Y`.

Examples from the shop: `customer_id → customer_name` (a customer id belongs to one name), `product_id → product_price`, `order_id → order_date`, `order_id → customer_id` (an order is placed by one customer). Non-examples: `customer_city → customer_name` (two customers can live in the same city), `order_id → product_id` (an order has several lines).

Three facts about FDs worth knowing:

1. **An FD is a rule about the real world, not about today's rows.** A sample of data can *refute* `A → B` (two rows agree on A and differ on B) but never prove it; the business rules do. In the lab you test candidates against the data with `GROUP BY … HAVING COUNT(DISTINCT …) > 1` — if that returns rows, the FD is false.
2. **Keys are just FDs.** A set of columns is a **superkey** if it determines *all* columns; a **candidate key** is a minimal superkey (no column can be removed). In `sales_wide` no single column determines everything, but `(order_id, product_id)` does — it is the only candidate key.
3. **Armstrong's axioms** let you derive more FDs: if `A → B` and `B → C` then `A → C` (transitivity); if `A → B` then `A, X → B` (augmentation); and `A → B, C` splits into `A → B` and `A → C`. The set of all columns determined by `X` is its **closure** `X⁺`; if `X⁺` is every column, `X` is a superkey.

For `sales_wide` the dependencies are:

```text
order_id               → order_date, customer_id
customer_id            → customer_name, customer_city
product_id             → product_name, product_price
order_id, product_id   → qty                       (the key)
```

A column is **prime** if it belongs to some candidate key (`order_id`, `product_id`) and **non-prime** otherwise (everything else).

## 4. First normal form (1NF) — atomic values, no repeating groups

A table is in **1NF** if every cell holds **one atomic value**, every row is distinct (there is a key), and there are no repeating groups. The classic violation is a "list in a cell":

| order_id | customer | products |
|---|---|---|
| 101 | Asha Rao | Pixel Phone, Python Crash Course |
| 102 | Asha Rao | Chef Knife, Coffee Maker |

You cannot ask this table "which orders contain a Coffee Maker?" without string-splitting, cannot enforce that each product exists, and cannot store a quantity per product. **Fix:** one row per (order, product) — exactly the shape of `sales_wide` above. Columns like `product1, product2, product3` are the same mistake in disguise (a repeating group across columns).

(Some databases offer array and JSON columns. Used for data you never filter or join on, that is fine; used for facts you query, it breaks 1NF's purpose.)

`sales_wide` is in 1NF. It is also what a naive spreadsheet export gives you, which is why it is the usual starting point.

## 5. Second normal form (2NF) — the whole key

A table is in **2NF** if it is in 1NF and **no non-prime column depends on only part of a composite key** (a *partial dependency*). If the key is a single column, 2NF is automatic.

In `sales_wide` the key is `(order_id, product_id)`, but:

- `product_name` and `product_price` depend only on `product_id` — half the key.
- `order_date`, `customer_id`, `customer_name` and `customer_city` depend only on `order_id` — the other half.

Only `qty` depends on the **whole** key. This is exactly where the anomalies came from: product facts repeat for every order that contains the product, order facts for every line. **Fix:** move each partial dependency to a table keyed by its determinant.

```mermaid
flowchart TD
    W["sales_wide<br/>key: order_id + product_id<br/>9 columns"] --> OL["order_lines<br/>order_id, product_id, qty"]
    W --> OR["orders_2nf<br/>order_id, order_date, customer_id, customer_name, customer_city"]
    W --> PR["products<br/>product_id, product_name, product_price"]
```

The seven example rows become:

| order_lines: order_id | product_id | qty |
|---|---|---|
| 101 | 1 | 1 |
| 101 | 9 | 1 |
| 102 | 5 | 1 |
| 102 | 6 | 1 |
| 107 | 2 | 1 |
| 107 | 11 | 1 |
| 108 | 6 | 1 |

| products: product_id | product_name | product_price |
|---|---|---|
| 1 | Pixel Phone | 699 |
| 2 | Galaxy Phone | 799 |
| 5 | Chef Knife | 89 |
| 6 | Coffee Maker | 129 |
| 9 | Python Crash Course | 39 |
| 11 | Gift Card | 50 |

Coffee Maker's price now exists **once**, though it was ordered twice. `orders_2nf` has four rows (101, 102, 107, 108) and still repeats Asha's name and city on 101 and 102.

## 6. Third normal form (3NF) — nothing but the key

A table is in **3NF** if it is in 2NF and **no non-prime column depends on another non-prime column** (a *transitive dependency*): `key → customer_id → customer_name`. In `orders_2nf`, `order_id → customer_id` and `customer_id → customer_name, customer_city`, so name and city depend on the key only *through* `customer_id`. **Fix:** move them to their own table.

| customers: customer_id | name | city |
|---|---|---|
| 1 | Asha Rao | Bengaluru |
| 5 | Emma Schmidt | Berlin |
| 6 | Farah Khan | Bengaluru |

| orders: order_id | order_date | customer_id |
|---|---|---|
| 101 | 2025-03-02 | 1 |
| 102 | 2025-04-18 | 1 |
| 107 | 2025-07-15 | 5 |
| 108 | 2025-08-09 | 6 |

Now Asha's move is **one** `UPDATE` on one row. George can be inserted into `customers` without any order. Deleting order 107 leaves Emma and the Galaxy Phone intact. The schema is exactly the shop schema of [lesson 02](02_relational_model_and_keys.ipynb):

```mermaid
erDiagram
    CUSTOMERS ||--o{ ORDERS : places
    ORDERS ||--|{ ORDER_LINES : contains
    PRODUCTS ||--o{ ORDER_LINES : "appears in"
    CUSTOMERS {
        int customer_id PK
        string name
        string city
    }
    ORDERS {
        int order_id PK
        string order_date
        int customer_id FK
    }
    ORDER_LINES {
        int order_id PK
        int product_id PK
        int qty
    }
    PRODUCTS {
        int product_id PK
        string product_name
        float product_price
    }
```

Most production schemas aim for 3NF. A memorable summary of 3NF: *every non-key attribute depends on the key, the whole key, and nothing but the key.*

**Lossless decomposition.** Splitting is only legitimate if joining the pieces back gives **exactly** the original rows — no row lost, none invented. A split of `R` into `R1` and `R2` is lossless when the columns they share form a key of at least one of them (here `order_id`, `customer_id`, `product_id` are keys of the tables they point to). The lab proves it by joining back and comparing with `EXCEPT`.

## 7. Boyce–Codd normal form (BCNF) — every determinant is a key

3NF has a loophole: it tolerates a dependency `X → Y` where `X` is not a key, as long as `Y` is a prime attribute. **BCNF** closes it: for every non-trivial FD `X → Y`, `X` must be a **superkey**.

The standard example: a school where each tutor teaches one subject, and a student has one tutor per subject:

| student | subject | tutor |
|---|---|---|
| Ana | Math | Dr. Rao |
| Ana | Physics | Dr. Lee |
| Ben | Math | Dr. Rao |
| Cy | Math | Dr. Kim |

FDs: `(student, subject) → tutor` and `tutor → subject`. Candidate keys: `(student, subject)` and `(student, tutor)`. Every column is prime, so the table **is** in 3NF. But `tutor → subject` has a determinant (`tutor`) that is not a key, so it is **not in BCNF** — and it has anomalies: the fact "Dr. Kim teaches Math" is stored once per student, and if Cy leaves, we lose it.

**Fix:** decompose into `tutor_subject(tutor, subject)` (key: tutor) and `student_tutor(student, tutor)` (key: student + tutor).

**The price.** The original rule `(student, subject) → tutor` — "a student has one tutor per subject" — can no longer be checked by a key or `UNIQUE` constraint: nothing stops you inserting Ana with *both* Dr. Rao and a new Math tutor. BCNF decompositions sometimes cannot **preserve** every dependency. 3NF decompositions always can. That is the real reason many practitioners stop at 3NF. The lab demonstrates the lost rule with an actual insert.

## 8. Fourth and fifth normal forms (overview)

- **4NF** removes **multi-valued dependencies**. If an employee has a *set* of skills and an *independent* set of spoken languages, storing `(employee, skill, language)` forces every skill × language combination (Ana: 2 skills × 3 languages = 6 rows). Split into `employee_skill` and `employee_language`.
- **5NF** (project-join normal form) removes redundancy that can only be repaired by splitting into **three or more** tables and joining them back (a *join dependency*). It is rare outside textbooks.

In practice: know 1NF–3NF cold, be able to explain BCNF, and recognise 4NF when you see a table that is the cross-product of two independent lists.

## 9. Denormalization — breaking the rules on purpose

Normalised schemas are optimised for **correct writes**. Reads that need data from many tables pay for joins. **Denormalization** means deliberately storing redundant data to make reads cheaper. It is a performance decision, and it comes with a bill: you must now keep the copies in sync.

Common, legitimate cases:

| Technique | Example | Keep consistent by |
|---|---|---|
| **Copy a value at write time** | `order_items.unit_price` is the price *at purchase* — not redundant, history (the product price may change later) | it is a snapshot; never updated |
| **Derived/cached column** | `orders.total` stored beside the lines | trigger, application code, or recompute nightly |
| **Counter** | `products.review_count` | update in the same transaction as the review insert |
| **Summary table / materialized view** | daily revenue per product | scheduled refresh |
| **Wide reporting tables** | star schema (below) | rebuilt from the normalised source |

Rule of thumb: **normalise first, denormalise when measurements show a real read bottleneck, and document each copy and its owner.** For OLAP workloads ([lesson 01](01_what_is_a_database.md)), flattened schemas are the norm.

### Star and snowflake schemas

Analytics warehouses use **dimensional modelling**: one central **fact table** (one row per event — a sale line — with numeric measures and foreign keys) surrounded by **dimension tables** (descriptive context: customer, product, date).

```mermaid
flowchart TD
    F["fact_sales<br/>order_id, date_key, customer_key, product_key, qty, amount"]
    D1["dim_customer<br/>name, city, country"]
    D2["dim_product<br/>name, category, brand"]
    D3["dim_date<br/>day, month, quarter, year"]
    F --> D1
    F --> D2
    F --> D3
```

In a **star schema** the dimensions are flat, deliberately denormalised (`dim_product` holds the category name directly). In a **snowflake schema** they are normalised further (`dim_product → dim_category`). Stars need fewer joins and read faster; snowflakes save space and avoid duplication. Warehouses (BigQuery, Snowflake, Redshift) are built around the star.

## Visualize it

The whole process, applied to our table:

```mermaid
flowchart TD
    A["sales_wide<br/>key: order_id + product_id<br/>facts about orders, customers, products and lines mixed together"]
    A -->|"partial dependencies on order_id and on product_id"| B["2NF:<br/>order_lines + orders_2nf + products"]
    B -->|"transitive: order_id to customer_id to name, city"| C["3NF:<br/>order_lines + orders + customers + products"]
    C -->|"tables where a determinant is not a key"| D["BCNF:<br/>split again (the tutor example)"]
    C -->|"reads too slow, measured"| E["Denormalise selectively:<br/>cached totals, star schema"]
```

**Reading the diagram:** each step is triggered by a specific kind of dependency. The first three arrows are mechanical: find the FDs, move each offender into a table keyed by its determinant. The last arrow is a choice, made with measurements rather than habit.

## Common mistakes

- **Normalising by gut feeling instead of from dependencies.** Write down the FDs and candidate keys first; then each decomposition step is forced.
- **Treating a sample of data as proof of an FD.** `customer_name → customer_city` may hold today by accident. FDs come from business rules.
- **Splitting without a way back.** If the pieces share no key column, the join invents rows (a lossy decomposition). Always keep the determinant in both tables.
- **Forgetting that history is not redundancy.** The price paid in `order_items.unit_price` is a snapshot of a fact about the *sale*, not a copy of `products.price`. "Normalising" it away rewrites history when prices change.
- **Over-normalising lookup values.** A table for every two-value status column makes reads painful for no benefit; use a `CHECK` list or a small lookup table, depending on how often values change.
- **Using comma-separated lists, `tag1, tag2, tag3` columns, or JSON blobs for queryable facts.** Use a child table (1NF).
- **Denormalising without an owner.** Every copy needs a statement of who updates it, when and how to repair it. Unowned copies drift.
- **Equating "normalised" with "correct".** A 3NF schema can still have bad names, missing constraints or no indexes. Normalization removes redundancy; it does not model the business for you ([lesson 12](12_database_design_case_study.md)).

## Interview corner

**Q1. What is normalization, and why do we do it?**

<details><summary>Answer</summary>

Organising tables so that each fact is stored once, using functional dependencies to decide how to split them. It prevents update, insert and delete anomalies and reduces inconsistency and redundant storage. The cost is more tables and more joins on reads.
</details>

**Q2. Define 1NF, 2NF and 3NF in one sentence each.**

<details><summary>Answer</summary>

1NF: atomic cells, no repeating groups, every row identifiable by a key. 2NF: 1NF plus no non-key column depends on only part of a composite key. 3NF: 2NF plus no non-key column depends on another non-key column (no transitive dependencies) — every non-key column depends on "the key, the whole key and nothing but the key".
</details>

**Q3. What is a functional dependency, and how do you find a candidate key from them?**

<details><summary>Answer</summary>

`X → Y` means equal `X` values force equal `Y` values. Compute the closure of a set of attributes using the FDs (and Armstrong's axioms); if the closure contains every column the set is a superkey, and a minimal such set is a candidate key.
</details>

**Q4. What is the difference between 3NF and BCNF? Give an example.**

<details><summary>Answer</summary>

3NF allows a dependency `X → Y` when `X` is not a key if `Y` is part of a candidate key; BCNF requires every determinant to be a superkey. Example: `(student, subject, tutor)` with `tutor → subject` is in 3NF (subject is prime) but not BCNF. Decomposing to BCNF can lose the dependency `(student, subject) → tutor`, which is why 3NF is often the practical target.
</details>

**Q5. Show the three anomalies on an `orders` table that also stores customer name and city.**

<details><summary>Answer</summary>

Update: changing a customer's city means editing every one of their order rows; missing one leaves contradictory data. Insert: a customer with no orders cannot be stored (no order key). Delete: removing a customer's only order also removes the only copy of their name and city.
</details>

**Q6. When would you deliberately denormalise?**

<details><summary>Answer</summary>

When measurements show joins or aggregations are the read bottleneck and the data is read far more than written: stored totals and counters, summary tables, materialized views, snapshot columns such as the price at purchase, and star-schema warehouses. Document each copy, who maintains it, and how it is refreshed or repaired.
</details>

**Q7. What is a lossless decomposition?**

<details><summary>Answer</summary>

A split of a table into two or more whose natural join reproduces exactly the original rows. It is guaranteed when the shared columns are a key of at least one of the pieces. A lossy split (shared column not a key) produces spurious extra rows on the join.
</details>

## Exercises

### Exercise 1 — which normal form is broken? (easy)

`employee(emp_id, name, phones)` stores `phones` as the text `"555-0101, 555-0199"`. Name the normal form it violates, describe one query it makes hard, and give the fix.

<details><summary>Solution</summary>

It violates **1NF** (a non-atomic cell). "Who has the number 555-0199?" needs `LIKE '%555-0199%'`, which can also match a longer number and cannot use an index; you also cannot constrain each phone number. Fix: a child table `employee_phone(emp_id, phone)` with key `(emp_id, phone)` and a foreign key to `employee`.
</details>

### Exercise 2 — find the key (easy)

`enrol(student_id, course_id, student_name, course_title, grade)` has FDs `student_id → student_name`, `course_id → course_title`, `(student_id, course_id) → grade`. Give the candidate key and the highest normal form the table satisfies.

<details><summary>Solution</summary>

The closure of `{student_id, course_id}` contains all five columns and neither attribute alone does (`student_id⁺ = {student_id, student_name}`), so the **candidate key is `(student_id, course_id)`**. `student_name` and `course_title` depend on part of the key, so 2NF is violated — the table is in **1NF** only. Decompose to `student(student_id, student_name)`, `course(course_id, course_title)` and `enrol(student_id, course_id, grade)`.
</details>

### Exercise 3 — decompose an invoice (medium)

`invoice(invoice_no, invoice_date, client_id, client_name, client_email, line_no, item_code, item_description, unit_price, quantity)` has key `(invoice_no, line_no)`. FDs: `invoice_no → invoice_date, client_id`; `client_id → client_name, client_email`; `item_code → item_description, unit_price`; `(invoice_no, line_no) → item_code, quantity`. Decompose to 3NF.

<details><summary>Solution</summary>

- 2NF: invoice-level facts depend on `invoice_no` only, item facts on `item_code` (which depends on the key through the line).
- 3NF: `client_name`, `client_email` depend on `client_id`, not directly on the key.

Result:
- `client(client_id PK, client_name, client_email)`
- `invoice(invoice_no PK, invoice_date, client_id FK)`
- `item(item_code PK, item_description, unit_price)`
- `invoice_line(invoice_no, line_no, item_code FK, quantity; PK invoice_no + line_no)`

If `unit_price` must record the price *at sale*, also keep a `unit_price` snapshot column in `invoice_line` — that is history, not redundancy.
</details>

### Exercise 4 — 3NF but not BCNF (medium)

`address(city, street, zip)` has FDs `(city, street) → zip` and `zip → city`. Find the candidate keys and decide whether the table is in 3NF and in BCNF.

<details><summary>Solution</summary>

Candidate keys: `(city, street)` and `(street, zip)` (the second works because `zip → city`). All attributes are prime, so the table is in **3NF**. The determinant `zip` of `zip → city` is not a superkey, so it is **not in BCNF**. The BCNF split `zip_city(zip, city)` and `street_zip(street, zip)` loses the rule `(city, street) → zip`, so it can no longer be enforced by a key — a trade-off to mention.
</details>

### Exercise 5 — spot the anomalies (medium)

A `project_staff(project, employee, employee_dept, dept_head)` table lists which employees work on which projects. `employee → employee_dept` and `employee_dept → dept_head`. Describe one update, one insert and one delete anomaly, and give a 3NF design.

<details><summary>Solution</summary>

- **Update:** a department gets a new head — every row of every employee in that department must change.
- **Insert:** a new department with a head but no staff on any project cannot be recorded (no key to put it under).
- **Delete:** if the last project row of an employee is removed, we also lose the fact "this employee belongs to department D" and possibly D's head.

3NF: `project_staff(project, employee)` (key: both), `employee(employee, dept)`, `department(dept, dept_head)` — `dept_head` depended on `employee` only transitively through `dept`.
</details>

### Exercise 6 — should you denormalise? (hard)

A product page shows the average rating and review count. Reviews are in a normalised `reviews(review_id, product_id, rating)` table with 40 million rows; the page is requested 2,000 times a second, while new reviews arrive at 5 per second. Propose a design.

<details><summary>Solution</summary>

Computing `AVG(rating)` and `COUNT(*)` per page view is a heavy aggregate repeated thousands of times for data that changes rarely: read-heavy, write-light — a good case for **controlled denormalisation**.

- Keep `reviews` as the source of truth.
- Add `review_count` and `rating_sum` columns on `products` (a running sum avoids recomputing; the average is `rating_sum / review_count`).
- Update them **in the same transaction** that inserts, edits or deletes a review (or via a trigger), so they cannot drift.
- Add a periodic job that recomputes them from `reviews` and fixes any discrepancy.
- Alternatively cache the figures ([caching lesson](../../10-system-design/01-fundamentals/04_caching.md) of the system design track) with a short TTL if slight staleness is acceptable.

Trade-off: five extra writes per second and a little extra code, in exchange for a constant-time page read.
</details>

## Recap

- Normalization stores each fact **once** and links tables by keys, preventing **update, insert and delete anomalies**.
- A **functional dependency** `X → Y` is a rule of the business; keys are the dependencies that determine every column. Samples of data can only refute an FD.
- **1NF:** atomic cells and a key. **2NF:** no partial dependency on part of a composite key. **3NF:** no transitive dependency. Mnemonic: *the key, the whole key, nothing but the key.*
- **BCNF:** every determinant must be a superkey; decomposing to BCNF may lose a dependency, which 3NF never does.
- Every decomposition must be **lossless**: joining the parts reproduces the original rows.
- **4NF** separates independent multi-valued facts; **5NF** handles join dependencies (rare).
- **Denormalise deliberately** for measured read performance (counters, snapshots, summary tables, star schemas), and own every copy.

## Go deeper

- [William Kent — A Simple Guide to Five Normal Forms](https://www.bkent.net/Doc/simple5.htm) — the classic short article that explains 1NF to 5NF with plain examples.
- [Normalization — Database normalization (Wikipedia)](https://en.wikipedia.org/wiki/Database_normalization) — a compact reference of each normal form with examples and the history of the terms.
- [Boyce–Codd normal form (Wikipedia)](https://en.wikipedia.org/wiki/Boyce%E2%80%93Codd_normal_form) — the 3NF-versus-BCNF gap, with the tutor-style example and the lost-dependency discussion.
- [Stanford CS145 — Introduction to Databases](https://web.stanford.edu/class/cs145/) — a university course whose design-theory lectures cover functional dependencies, closures and decomposition.
- [Designing Data-Intensive Applications](https://dataintensive.net/) — the chapters on data models explain when normalised and denormalised ("document") models fit.
- [PostgreSQL docs — Materialized views](https://www.postgresql.org/docs/current/rules-materializedviews.html) — the built-in tool for stored, refreshable summaries.

**Next:** [lesson 10 — Indexes and query performance](10_indexes_and_query_performance.ipynb).
