# Payment system — charge once, book it correctly, and prove it every night

**10 · System design › Case studies · Lesson 11** · ~90 min · Level: Core · Prerequisites: [API design](../01-fundamentals/10_api_design.md), [message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [transactions and concurrency](../../02-core-cs/01-databases/11_transactions_and_concurrency.md) · updated: 2026-12-26

## What you'll learn

- Design the payment service of a marketplace: take money from buyers through a payment provider, keep the platform's share, and owe the rest to sellers.
- Record every movement of money in a **double-entry ledger**, and follow one €100.00 payment through it.
- Make a payment **idempotent** at every hop: buyer, your service, provider, webhook, ledger.
- Handle the case that makes payments hard: a timeout after which **nobody knows** whether the card was charged.
- Design refunds and **reconciliation**, the nightly comparison that finds what everything else missed.
- Explain what PCI DSS means for the architecture, and why card numbers should never reach your servers.
- Argue when it is right to refuse a request instead of guessing.

## Big picture

> **Try it first.** Take 45 minutes and a blank page: "Design the payment system of an online marketplace." Then read on and compare.

Think of a careful shopkeeper with a paper cash book. No line is ever erased: a mistake is corrected with a second line. Every evening, the money in the till is compared with the book. If the two differ, somebody finds out why before going home.

A payment system is that shopkeeper, automated. The traffic is modest. What makes the system special is a different set of rules:

| | A news feed | A payment system |
|---|---|---|
| Lost request | the user reloads | a buyer paid, and nothing was shipped |
| Repeated request | a duplicate post | a buyer paid **twice** |
| Slightly stale data | nobody notices | a seller withdraws money that is not there |
| Failure of a partner | hide a widget | you don't know whether the money moved |
| When in doubt | show something | **stop, and find out** |

You also don't move the money yourself. A **payment service provider** (PSP, for example Stripe or Adyen) talks to the card networks and banks. The most important data of your system therefore lives in **two places that share no transaction**: your database and the provider's. Nearly every hard part of this design follows from that sentence.

## 1. Requirements

**Functional**

- A buyer pays for an order by card. This is a **pay-in**.
- The platform keeps a commission. The rest is owed to the seller and paid out later.
- Support staff can refund a payment, fully or partly.
- Buyers, sellers and accountants can see the state and history of every payment.
- Every night the system compares its books with the provider and the bank.

**Non-functional** (assumed targets)

| Quality | Target | Consequence |
|---|---|---|
| Correctness | no double charge, no unexplained cent | idempotency, a ledger, reconciliation |
| Durability | an acknowledged payment is never lost | synchronous replication |
| Availability | 99.95 % for starting a payment | redundancy, but **not** at the price of correctness |
| Latency | our own share under 300 ms at p99 | the provider adds 1–3 s, which we can't change |
| Auditability | every balance explainable, records kept for 10 years | append-only history |

**Out of scope:** fraud scoring, tax, subscriptions, currency exchange, and the payout run to sellers, which appears only as a ledger entry.

**Questions to ask the interviewer**

1. Do we hold the card data, or does a provider? *(A provider. This removes the largest compliance burden.)*
2. Do we charge at once or when the goods ship? *(At once. Exercise 4 looks at the alternative.)*
3. One provider or several? *(One now, a second one later.)*

## 2. Estimates

Assume **5 million payments per day**. One day ≈ 10⁵ s, and 1 KB = 1,000 bytes.

| Quantity | Calculation | Result |
|---|---|---|
| Payments, average | 5 × 10⁶ ÷ 10⁵ s | **50/s** |
| Payments, normal peak | 3 × average | **150/s** |
| Payments, sale day (assume 10 × average) | 10 × 50 | **500/s** |
| Database transactions, about 4 per payment | 4 × 50, 150, 500 | 200/s, 600/s, **2,000/s** |
| Ledger entries, about 6 per payment | 6 × 5 M | 30 M per day |
| Ledger storage at 200 B per entry | 30 M × 200 B | 6 GB/day, 2.2 TB/year, **22 TB in 10 years** |
| Open calls to the provider (2 s each) | 150/s × 2 s | 300 at peak |

What the numbers decide:

- **The write rate fits one relational database** (a few thousand writes/s per node), although a sale day comes close to its limit. Transactions are worth more here than horizontal scale.
- **Old ledger data must move out of the way.** Partition the entries by month and move closed months to cheaper storage.
- **A slow provider is dangerous.** If its calls hang until a 30-second timeout, 150/s × 30 s = **4,500 calls** are open instead of 300. They need their own limited pool.
- **Rare cases are not rare.** If 0.1 % of the calls end without a clear answer, that is **5,000 payments per day**. People can't sort those out by hand.

## 3. API

```http
POST /v1/payments
Idempotency-Key: order-8812-attempt-1

{ "order_id": "8812", "amount": 10000, "currency": "EUR",
  "payment_method": "pm_PLACEHOLDER_TOKEN" }

201 Created
{ "id": "pay_71", "status": "requires_action",
  "next_action": { "type": "redirect", "url": "https://bank.example/confirm" } }
```

| Call | Meaning |
|---|---|
| `POST /v1/payments` | create a payment and try to charge it |
| `GET /v1/payments/{id}` | current state; the checkout page polls it while a payment is unclear |
| `POST /v1/payments/{id}/refunds` | refund `amount`; needs its own idempotency key |
| `POST /v1/webhooks/{provider}` | called by the provider, not by our clients |

Four details matter:

- **`amount` is an integer in the smallest unit of the currency.** 10000 means €100.00. Section 6.1 explains why.
- **`payment_method` is a token**, not a card number. The browser got it directly from the provider.
- **The server looks up what the order costs.** It never trusts an amount from the browser: a mismatch is an error.
- **`requires_action`** means that the bank wants a confirmation from the buyer (3-D Secure, usually in the banking app).

The general rules for idempotency keys are in [lesson 10](../01-fundamentals/10_api_design.md).

## 4. Data model

```mermaid
erDiagram
    PAYMENT ||--o{ ATTEMPT : "is tried by"
    PAYMENT ||--o{ REFUND : "is returned by"
    ATTEMPT ||--o| LEDGER_TXN : "books"
    REFUND ||--o| LEDGER_TXN : "books"
    LEDGER_TXN ||--|{ LEDGER_ENTRY : "contains"
    ACCOUNT ||--o{ LEDGER_ENTRY : "collects"
```

```sql
CREATE TABLE payments (
    payment_id     TEXT PRIMARY KEY,
    order_id       TEXT   NOT NULL,
    seller_id      TEXT   NOT NULL,
    amount_minor   BIGINT NOT NULL CHECK (amount_minor > 0),
    currency       CHAR(3) NOT NULL,
    status         TEXT   NOT NULL,
    refunded_minor BIGINT NOT NULL DEFAULT 0
);
-- at most one living payment per order, whatever the clients do
CREATE UNIQUE INDEX one_active_payment ON payments (order_id)
    WHERE status NOT IN ('failed', 'cancelled');

CREATE TABLE attempts (
    attempt_id   TEXT PRIMARY KEY,    -- also our idempotency key at the provider
    payment_id   TEXT NOT NULL REFERENCES payments,
    provider     TEXT NOT NULL,
    provider_ref TEXT,                -- the provider's id, once we know it
    status       TEXT NOT NULL,       -- submitted | succeeded | failed | unknown
    created_at   TIMESTAMP NOT NULL
);

CREATE TABLE ledger_txns (
    txn_id    TEXT PRIMARY KEY,
    source_id TEXT NOT NULL,          -- attempt, refund or report line
    kind      TEXT NOT NULL,          -- capture | fee | refund | settlement | payout
    UNIQUE (source_id, kind)          -- the same event is booked once
);
CREATE TABLE ledger_entries (
    txn_id       TEXT   NOT NULL REFERENCES ledger_txns,
    line_no      INT    NOT NULL,
    account_id   TEXT   NOT NULL,
    amount_minor BIGINT NOT NULL,     -- + is a debit, - is a credit
    currency     CHAR(3) NOT NULL,
    PRIMARY KEY (txn_id, line_no)
);
```

Three smaller tables complete the picture: `idempotency_keys` (client, key, hash of the request, stored response), `webhook_events` (provider, event id, raw body) and `outbox` (events for other services).

Two access patterns need their own index: "attempts without an answer, older than a minute" (`status`, `created_at`), and "all entries of one account in a month" (`account_id` within monthly partitions).

**Why a relational database?** Recording a success changes the payment, the attempt, the ledger and the outbox **together or not at all**. That is a multi-row transaction, exactly what a relational database is built for. A key-value store would give more writes per second, which we don't need, and take away the transaction, which we do.

**Payment and ledger are separate on purpose.** `payments` answers "what is happening with this order?" and its rows change. The ledger answers "where is the money?" and its rows never change.

## 5. High-level design

```mermaid
flowchart TD
    B["Buyer's browser"] -- "1 · card data" --> FORM["Provider's card form<br/>returns a token"]
    B -- "2 · token + order" --> API["Payment API"]
    API -- "3 · save first" --> DB[("Payments DB<br/>payments, ledger, outbox")]
    API -- "4 · charge" --> P["Payment provider"]
    P -- "5 · webhooks" --> WH["Webhook receiver"]
    WH --> DB
    RES["Resolver<br/>unclear attempts"] --> DB
    RES -- "ask again" --> P
    FILES["Provider's settlement file,<br/>bank statement"] -- "every night" --> REC["Reconciliation"]
    REC --> DB
    DB -- "outbox events" --> Q["Queue"]
    Q --> O["Orders, e-mail,<br/>analytics"]
```

**The write path: a buyer pays €100.00**

1. The checkout page contains a form that the **provider** serves. The card number goes from the browser to the provider, which returns a token.
2. The browser sends the token and the order to our API, with an idempotency key.
3. In **one transaction** the API inserts the key, the payment and an attempt with the status `submitted`. It commits **before** it calls anybody.
4. The API calls the provider and passes the `attempt_id` as the idempotency key of that call.
5. The answer is "succeeded". A second transaction updates the attempt and the payment, books the ledger entries and adds an event to the outbox.
6. The order service consumes the event and ships the goods. ([Case 18](18_online_shop_and_flash_sales.md), section 6.5, shows order, stock and payment as one saga.)

Beginners leave out step 3. If the service crashes between 3 and 5, the `submitted` row is the only evidence that a charge may be on its way.

**The read path** is dull, as it should be: `GET /v1/payments/{id}` reads one row from the primary. A cache would save a load that we don't have, and it could show "not paid" to somebody who has just paid.

**Inline call or queue?** A queue survives provider outages better. But the buyer is standing at the checkout, and a bank confirmation needs their immediate reaction. Decision: call inline with a limit of about 10 s, and hand everything unclear to the resolver. For charges without a waiting buyer, such as monthly invoices, choose the queue.

**The payment as a state machine.** Only the arrows below are allowed. Every update names the state it expects (`UPDATE … WHERE status = 'processing'`), so a late or repeated message can't move a payment backwards.

```mermaid
flowchart LR
    C["created"] --> PR["processing"]
    PR --> RA["requires action"]
    RA --> PR
    PR --> S["succeeded"]
    PR --> F["failed"]
    PR --> U["unknown"]
    U --> S
    U --> F
    RA --> X["cancelled"]
    S --> R["refunded<br/>partly or fully"]
    S --> D["disputed"]
```

Real providers have [more states](https://docs.stripe.com/payments/paymentintents/lifecycle). The one that matters most is shown by none of them, because it exists only on your side: **unknown**.

## 6. Deep dives

### 6.1 The ledger: every cent has two sides

A naive design runs `UPDATE balances SET amount = amount + 90 WHERE seller = 42`. After a bug, the number is wrong, and nobody can say since when or why.

**Double-entry bookkeeping** has solved this for centuries. Money never appears or disappears, it only moves **between accounts**. Every transaction has at least two entries, and the entries **sum to zero**. By convention one side is called **debit**, the other **credit**. We store debits as positive and credits as negative numbers.

An account is any place where money can be, or any reason for which it is owed:

| Account | Type | Meaning | Grows with |
|---|---|---|---|
| `provider_clearing` | asset | the provider holds it for us | debit (+) |
| `bank` | asset | our bank account | debit (+) |
| `seller:42` | liability | we owe it to the seller | credit (−) |
| `commission` | income | our share | credit (−) |
| `provider_fees` | expense | what the provider charges us | debit (+) |

Now follow €100.00. The commission is 10 %, and we assume a provider fee of 1.4 % + €0.25, which is €1.65. All amounts are in cents:

| # | Event | `provider_clearing` | `bank` | `seller:42` | `commission` | `provider_fees` | Sum |
|---|---|---|---|---|---|---|---|
| 1 | buyer charged €100.00 | +10,000 | | −9,000 | −1,000 | | 0 |
| 2 | provider keeps its fee | −165 | | | | +165 | 0 |
| 3 | provider pays the rest to our bank | −9,835 | +9,835 | | | | 0 |
| 4 | we pay the seller | | −9,000 | +9,000 | | | 0 |
| | **Balance** | **0** | **+835** | **0** | **−1,000** | **+165** | **0** |

Read the last row: the provider owes us nothing, we owe the seller nothing, and the bank holds €8.35. That is our commission (€10.00) minus the fee (€1.65). The books explain every cent.

Look at `provider_clearing` once more. Such a **clearing account** must return to zero when a story is complete. If it doesn't, something is missing, and the amount tells you how much. Stripe's internal ledger watches the same signal across all its flows ([Ledger: Stripe's system for tracking and validating money movement, 2024](https://stripe.com/blog/ledger-stripe-system-for-tracking-and-validating-money-movement)).

**Rules that keep the ledger trustworthy**

- **Entries are immutable.** The service's database user may insert and read entries, but not update or delete them. A wrong booking is corrected by a **reversing transaction**. Square built its accounting service on the same principle ([Books, 2019](https://developer.squareup.com/blog/books-an-immutable-double-entry-accounting-database-service/)).
- **One function writes to it.** It rejects a transaction whose entries don't sum to zero per currency. A nightly job checks the same thing again.
- **`UNIQUE (source_id, kind)`** makes booking idempotent. The direct answer and the webhook may both report the same success; the second insert changes nothing (`ON CONFLICT DO NOTHING`).

**Money is an integer.** In binary floating point, `0.1 + 0.2` gives `0.30000000000000004`. Over millions of additions, your books stop balancing. So store the **minor unit** (cents) as a 64-bit integer, always with its currency. Not every currency has cents: with [Stripe's API](https://docs.stripe.com/currencies), 1099 means $10.99, while 10 means ¥10.

Divisions still need a rule. The commission on €9.99 is 99.9 cents. Round **one** part and derive the other by **subtraction**: commission 100, seller 999 − 100 = 899. Rounding both parts separately creates or loses a cent sooner or later.

**Where do balances come from?** Summing all entries of an account is always right and soon too slow. There are three options:

| Option | Good | Bad |
|---|---|---|
| sum on every read | no second truth | slow for old accounts |
| update a balance row in the same transaction | exact and fast to read | every writer of that account waits for the same row lock |
| nightly snapshot + entries since then | no lock | the read adds up a few entries |

Decision: a balance row for **sellers**, because a payout must check it and one seller gets few payments per second. Snapshots for **platform accounts**. Every payment touches `provider_clearing`, and if a transaction holds that row lock for 5 ms, at most 1 ÷ 0.005 s = **200 payments/s** get through. The sale day needs 500.

### 6.2 Idempotency from end to end

The same payment can be repeated at five places, and each needs its own protection:

| Hop | How a repeat happens | Protection |
|---|---|---|
| Browser → our API | double click, retry after a lost answer | `Idempotency-Key`, stored in the same transaction as the payment |
| Two tabs, two keys | a new key for the same order | unique index: one living payment per order |
| Our API → provider | our retry after a timeout | `attempt_id` as the provider's idempotency key |
| Provider → webhook | delivery is repeated until we confirm | primary key (provider, event id) |
| Event → ledger, orders | queues deliver at least once | `UNIQUE (source_id, kind)`; consumers remember event ids |

A **key names an intention**, not a request. A buyer whose card was declined and who now tries another card has a *new* intention, and gets a new key. A client that got no answer still has the *old* intention, and must reuse the old key.

Three limits are easy to miss:

- **Same key, different content** (another amount) is a bug in the client. Compare a hash of the request and answer with an error.
- **Keys expire.** Stripe, for example, [may remove a key once it is at least 24 hours old](https://docs.stripe.com/api/idempotent_requests), and then treats a repeat as a **new** charge. Automatic retries must stop well before that.
- **Read keys from the primary.** A replica that is one second behind says "never seen this key", and the charge starts again.

The failover of the database is the same trap in disguise. With asynchronous replication, a promoted replica may lack the last `submitted` rows. Then the evidence is gone, and the buyer's retry starts a second charge. So this database replicates **synchronously**, at the price of one extra round trip per commit (about 0.5 ms inside a data centre).

The write path above follows a general pattern: commit the local work in short transactions **around** the remote call, never with the call inside. [Implementing Stripe-like Idempotency Keys in Postgres (Leach, 2017)](https://brandur.org/idempotency-keys) develops it in detail and calls these transactions *atomic phases*.

### 6.3 The timeout: when nobody knows

We called the provider and got no answer for 10 seconds. Either the request never arrived, or the charge failed, or it **succeeded** and the answer was lost. From our side these look identical.

| Reaction | If the charge had failed | If it had succeeded |
|---|---|---|
| Mark as failed, let the buyer pay again | fine | **charged twice** |
| Mark as succeeded, ship | **goods without payment** | fine |
| Mark as **unknown** and find out | fine, a bit later | fine, a bit later |

Only the third row is safe in both columns. The same holds for a `500` answer: Stripe's documentation calls its outcome [indeterminate](https://docs.stripe.com/error-low-level) and tells you not to use a new key until the first outcome is clear.

```mermaid
flowchart TD
    T["Timeout or 5xx"] --> U["attempt = unknown"]
    U --> R["Repeat with the SAME key<br/>after 2 s, 10 s, 1 min, ..."]
    R --> A{"Clear answer?"}
    A -- "succeeded" --> S["Book it, ship"]
    A -- "declined" --> F["Buyer may try again"]
    A -- "no" --> L{"Older than<br/>12 hours?"}
    L -- "no" --> R
    L -- "yes" --> Q["Stop repeating.<br/>Ask only: read API,<br/>settlement file, a person"]
```

The **resolver** is a background worker that runs this chart for every `unknown` attempt, and for every `submitted` attempt older than a minute (the service crashed). Because it repeats with the same key, the provider either returns the stored result or performs the charge for the first time.

If the buyer has given up in the meantime, a late success is unwelcome. So the resolver first checks whether the order is still open. If it was cancelled, it only **asks**, and refunds the money if it finds a success.

The buyer sees an honest sentence: "We are confirming your payment. Please don't pay again. We will e-mail you."

**Webhooks** often resolve the case before the resolver does. The receiver follows five rules:

1. Verify the signature over the **raw** body, and reject old timestamps.
2. Insert the event id. If it exists already, answer `200` and stop.
3. Answer `200` at once, and process later from the table.
4. **Don't trust the order.** Providers such as Stripe [don't guarantee it](https://docs.stripe.com/webhooks). Treat an event as a hint, and fetch the current state of the payment.
5. Don't rely on webhooks alone: some may never come.

### 6.4 Refunds are new payments, not an undo

A refund goes through the same machinery: its own row, its own key, its own unknown state. For a refund of €30.00 on our example, the ledger reverses the split:

| Account | Amount |
|---|---|
| `seller:42` | +2,700 |
| `commission` | +300 |
| `provider_clearing` | −3,000 |

Two problems are typical.

**Two refunds at the same moment.** Two support agents each refund €60 of a €100 payment. If the code first reads "€0 refunded" and then writes, both succeed. Reserve the amount in one atomic statement before you call the provider:

```sql
UPDATE payments
SET    refunded_minor = refunded_minor + 6000
WHERE  payment_id = 'pay_71'
  AND  refunded_minor + 6000 <= amount_minor;   -- 0 rows updated = refuse
```

If the provider refuses the refund for good, release the reservation.

**The seller has already been paid.** Then `seller:42` turns positive: the seller owes us money. We deduct it from the next payouts. The same applies to a **dispute**, where the buyer complains to their bank and the money is [taken back while the case is open](https://docs.stripe.com/disputes/how-disputes-work).

### 6.5 Reconciliation: the net under the net

Bugs, lost webhooks and human mistakes will still get through. **Reconciliation** compares independent records of the same money and lists the differences, called **breaks**.

```mermaid
flowchart LR
    L[("Our ledger")] --> M{"Match by<br/>reference, amount,<br/>currency"}
    S["Provider's<br/>settlement file"] --> M
    B["Bank statement"] --> M
    M -- "equal" --> OK["Closed"]
    M -- "different" --> C{"Known pattern?"}
    C -- "yes" --> A["Book the correction"]
    C -- "no" --> H["Queue for people,<br/>sorted by age and value"]
```

| Break | Likely cause | Resolution |
|---|---|---|
| provider has it, we don't | timeout never resolved | book it, then ship or refund |
| we have it, provider doesn't | we booked a success too early | reverse it, find the bug |
| amounts differ | a fee or rounding we didn't expect | book the difference as a fee, check the rule |
| missing today, there tomorrow | cut-off at midnight | wait one day before raising an alarm |

If 0.02 % of 5 million lines break, that is 1,000 cases a day. Most must be classified automatically, so that people see only the few dozen interesting ones. This is not an admission of poor engineering: two systems without a common transaction **can** drift apart, so the design needs a process that notices.

### 6.6 What PCI DSS means for the design

**PCI DSS** is the security standard for everybody who stores, processes or transmits card data. Version 4.0.1 is [the only active version since the end of 2024](https://blog.pcisecuritystandards.org/just-published-pci-dss-v4-0-1) (checked December 2026). Every system that touches card data, and everything connected to it, is **in scope**: hardened, logged, scanned and assessed. The best answer is therefore architectural: **keep the card data out**, and store only the provider's token, which is useless to a thief without our account.

| Option | Card data in our systems | Price |
|---|---|---|
| Redirect to the provider's page | none | the buyer leaves our site |
| Provider's fields embedded in our page | none | our page must be protected against malicious scripts |
| Our own form and vault | yes | full scope, but independent of one provider |

Decision: embedded fields. They keep the scope small, but not zero: whoever injects a script into our checkout page can put a fake form over the real one. The shortest questionnaire (SAQ A) therefore asks merchants with embedded forms to [confirm that their site is protected against such scripts](https://blog.pcisecuritystandards.org/faq-clarifies-new-saq-a-eligibility-criteria-for-e-commerce-merchants).

One rule holds for everybody: the three- or four-digit verification code **must not be stored after authorisation**, [not even encrypted](https://www.pcisecuritystandards.org/faqs/1280/). Check your log files too.

## 7. Failure modes and operations

| What breaks | How we notice | What the buyer sees | What the system does |
|---|---|---|---|
| Provider slow or down | error rate and latency per provider | "please try again later", no charge | [circuit breaker](../01-fundamentals/12_resilience_patterns.md); no *new* payments to it |
| Service crashes in mid-payment | `submitted` attempts older than 1 min | "we are confirming your payment" | the resolver finishes the attempt |
| Payments database down | health check, failed commits | "payments are unavailable" | **refuse** payments; fail over to the synchronous replica |
| Webhook endpoint down | no events for 5 min at a normal payment rate | nothing | the provider repeats; the resolver asks |
| Queue down | outbox grows | a late e-mail | events wait in the outbox |
| Bug books wrong amounts | clearing account ≠ 0, more breaks | possibly a wrong total | stop payouts, post reversing entries |

**Exactness over availability.** If the database is down, we could charge now and book later. We don't: a charge without a record is worse than a lost sale. In the terms of [lesson 08](../01-fundamentals/08_consistency_cap_and_consensus.md), this part of the system chooses consistency. But keep the refusal **small**. Browsing, the basket and the payment history (from a replica, with a timestamp) keep working.

**A second provider** improves availability, with one strict rule: an `unknown` attempt at provider A is never retried at provider B. B can't know A's idempotency keys, so that would be a perfect double charge. Only new payments and clearly failed attempts may switch.

**Metrics:** the success rate per provider and card type, the number and age of `unknown` attempts, the value of open breaks, and the sum of all ledger entries, which must be 0. A drop of the success rate from 92 % to 85 % is an incident, even when every server is healthy.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| One relational database | distributed SQL or a sharded store | one transaction covers payment, ledger and outbox | sustained load above a few thousand writes/s |
| Provider call inline | queue and worker | the buyer waits and may need to confirm | recurring charges; long provider outages |
| Balance row for sellers only | for all accounts, or for none | exact payouts without a hot row | sellers with hundreds of payments per second |
| Synchronous replication | asynchronous | no lost evidence, no double charge | never for this data |
| Refuse when unsure | accept and repair later | exactness is the product | small, reversible amounts such as loyalty points |

## Visualize it

This is the worst moment of the critical path: the charge succeeds, but the answer gets lost. Follow the attempt id `a1`.

```mermaid
sequenceDiagram
    participant B as Buyer
    participant A as Payment API
    participant D as Payments DB
    participant P as Provider
    participant R as Resolver
    B->>A: pay order 8812 (key K)
    A->>D: save key K, attempt a1 = submitted
    A->>P: charge EUR 100 (key a1)
    P-->>P: card charged
    P--xA: answer lost
    A->>D: attempt a1 = unknown
    A-->>B: we are confirming your payment
    B->>A: impatient second click (key K)
    A-->>B: same payment, still confirming
    R->>P: charge EUR 100 (key a1)
    P-->>R: stored result, succeeded
    R->>D: a1 = succeeded, book ledger
    P->>D: webhook: a1 succeeded
    Note over D: UNIQUE (a1, capture) rejects a second booking
```

**Reading the diagram:** four things happen twice: the click, the call to the provider, the news of the success and the booking. The buyer is charged once, because each repeat carries a name that the receiver already knows. Without the keys, the same picture shows a double charge.

## Common mistakes

- **Treating a timeout as a failure.** The charge may have succeeded. Mark it unknown, and repeat with the same key only.
- **Generating a new idempotency key for each retry.** The key then protects against nothing. It must be created with the intention and stored before the call.
- **Calling the provider inside a database transaction.** Locks are held for seconds, and a rollback can't undo the charge. Commit first, call, then commit the result.
- **Storing money as a float,** or as a number without a currency. Use integers in minor units plus the currency code.
- **Skipping reconciliation** because "we have idempotency". It protects against repeats, not against bugs, lost events or a changed fee.
- **Failing over an unclear payment to a second provider.** That is the surest way to charge twice.

## Interview corner

**Q1. Can you guarantee exactly-once payment?**

<details><summary>Answer</summary>

Not as a delivery guarantee: across two systems, an answer can always be lost. What you can build is **at-least-once attempts with an idempotent effect**: attempts repeat until there is a clear answer, and the shared key makes the provider charge once. This *effectively once* result depends on the provider honouring its keys and on our repeating within their lifetime. Reconciliation catches what is left.
</details>

**Q2. Traffic grows 100×. What changes?**

<details><summary>Answer</summary>

5,000 payments/s on average mean about 20,000 database transactions/s, far beyond one node.
- **Payments** shard easily by `payment_id`; the uniqueness per order then needs an id derived from the order, or a small lookup table.
- **The ledger** is harder, because a transaction touches a seller and a platform account. Give each shard its own platform sub-accounts (`provider_clearing#7`), so that every transaction stays on the seller's shard. Reports add the sub-accounts up.
- As a last step, make the ledger its own service that consumes events. That gives up the single transaction, and the books lag by seconds.
</details>

**Q3. The order must be "paid" exactly when the payment succeeds. They live in two services. How?**

<details><summary>Answer</summary>

Not with a distributed transaction. The payment service commits its state together with an outbox event, and the order service consumes the event idempotently. The two agree after a second or so. If the order can't be fulfilled any more, the compensation is a refund. That is a saga ([lesson 18](../01-fundamentals/18_microservices_and_architecture_patterns.md)): a chain of local transactions, each with a compensating step.
</details>

**Q4. A bug booked the wrong commission for 20,000 payments yesterday. What do you do?**

<details><summary>Answer</summary>

Stop the affected payouts first. Fix the rule. For every wrong transaction, post a reversing transaction and a correct one, both linked to the original and to the incident, and both idempotent (`kind = 'correction-2026-12-26'`), so that the repair script can be restarted. Never edit the old rows: reports that were already sent must stay reproducible.
</details>

**Q5. How do you test this system?**

<details><summary>Answer</summary>

With failures, not only with happy cases. A fake provider that can lose an answer, answer twice, answer late, and send webhooks in the wrong order. Kill the service after each step of the write path, and check two invariants afterwards: at most one successful charge per order, and a ledger that sums to zero. In production, a tiny real payment every few minutes, refunded automatically, tests the whole chain.
</details>

## Exercises

### Exercise 1 — book it (easy)

A buyer pays €49.90 for an item of seller 7. The commission is 12 %, and the provider keeps €0.95. (a) Write the ledger transactions for the charge, the fee and the transfer to our bank. (b) What does the platform earn?

<details><summary>Solution</summary>

Commission: 4,990 × 0.12 = 598.8, rounded to **599** cents. The seller gets the rest: 4,990 − 599 = **4,391**.

| Event | `provider_clearing` | `bank` | `seller:7` | `commission` | `provider_fees` |
|---|---|---|---|---|---|
| charge | +4,990 | | −4,391 | −599 | |
| fee | −95 | | | | +95 |
| transfer | −4,895 | +4,895 | | | |

Each row sums to zero, and `provider_clearing` ends at 0. The platform earns 599 − 95 = **504 cents**, €5.04. The bank holds €48.95, of which €43.91 belong to the seller.
</details>

### Exercise 2 — two browser tabs (medium)

A buyer opens the checkout of the same order in two tabs and clicks "Pay" in both. Each tab generated its own idempotency key. What happens in this design, and what should the second tab show?

<details><summary>Solution</summary>

- The keys differ, so the key table does not help.
- The first request inserts a payment for the order. The second insert violates the unique index `one_active_payment` and the transaction rolls back, **before** any call to the provider.
- The API turns this error into a useful answer: `409 Conflict` with the id of the existing payment. The second tab then shows that payment's state ("already paid" or "confirming").
- If the first payment ends as `failed`, the index no longer covers it, and a new payment is allowed.
</details>

### Exercise 3 — the provider hangs (medium)

At the normal peak of 150 payments/s, the provider stops answering. Your timeout is 10 s, and your service has 20 instances with 50 threads each. Threads are held during the call. What happens, and what do you change?

<details><summary>Solution</summary>

150/s × 10 s = **1,500 calls** would be open, but there are only 20 × 50 = 1,000 threads. They are all taken after 1,000 ÷ 150 ≈ 7 s. From then on, nothing works, not even `GET /payments/{id}` or the webhook receiver, which could have resolved the unclear cases.

Changes:
- **Bulkhead:** a separate pool for provider calls (say 25 per instance), or non-blocking calls. Reads and webhooks keep their own capacity.
- **Circuit breaker:** after, say, 50 % errors in 10 s, refuse new payments at once. "Please try again in a few minutes" is honest, and it creates no new unknown attempts.
- The resolver handles the `unknown` attempts with backoff and jitter, so that it doesn't hammer the recovering provider.
- A second provider for new payments only.
</details>

### Exercise 4 — charge on shipment (hard)

The marketplace now wants to charge when the goods leave the warehouse, often three days after the order, sometimes ten. Cards support this in two steps: **authorise** (reserve the money) and **capture** (take it). What changes in the state machine, the ledger and the jobs?

<details><summary>Solution</summary>

- **States:** `processing → authorised → succeeded` (after the capture), plus `authorised → cancelled` (released) and `authorised → expired`.
- **Ledger:** an authorisation moves no money, so it gets **no entry** in the money accounts. The ledger books at capture. 
- **Expiry:** reservations don't last. For online card payments, [Stripe lists windows of about a week](https://docs.stripe.com/payments/place-a-hold-on-a-payment-method) for the large networks. A job must act before that: capture early, or authorise again with the stored token (with the buyer's consent). A new authorisation can be declined. Then hold the parcel and ask the buyer.
- **Idempotency:** the capture is a separate step with its own key and its own unknown state.
</details>

## Recap

- The hard part is not the load. It is that your database and the provider's **share no transaction**.
- Commit the attempt **before** you call the provider, and use its id as the key of the call.
- A timeout means **unknown**. Repeat with the same key, ask, wait for the webhook. Never guess.
- The **double-entry ledger** is append-only, its entries sum to zero, and clearing accounts return to zero when a story is complete.
- Money is an integer in minor units with a currency.
- Every hop has its own protection against repeats: key, unique index, attempt id, event id, booking source.
- **Reconciliation** finds what everything else missed. Plan it from the start.
- Keep card data out of your systems, and prefer refusing a payment to guessing about one.

## Go deeper

- [Ledger: Stripe's system for tracking and validating money movement (2024)](https://stripe.com/blog/ledger-stripe-system-for-tracking-and-validating-money-movement) — clearing accounts and data-quality metrics on billions of events per day.
- [Designing robust and predictable APIs with idempotency (Stripe, 2017)](https://stripe.com/blog/idempotency) — retries, backoff and keys, explained by a provider.
- [Books, an immutable double-entry accounting database service (Square, 2019)](https://developer.squareup.com/blog/books-an-immutable-double-entry-accounting-database-service/) — the schema and the reasons behind an append-only ledger.
- [Stripe docs — webhooks](https://docs.stripe.com/webhooks) — signatures, repeats and ordering, from the sender's side.
- [Implementing Stripe-like Idempotency Keys in Postgres (Brandur Leach, 2017)](https://brandur.org/idempotency-keys) — tables, phases and a resolver in code.
- [PCI DSS at the PCI Security Standards Council](https://www.pcisecuritystandards.org/standards/pci-dss/) — the standard, its current version and the self-assessment questionnaires.

**Next:** [lesson 12 — Distributed job scheduler](12_distributed_job_scheduler.md).
