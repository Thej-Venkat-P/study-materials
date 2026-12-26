# Security fundamentals — who may do what, and what still holds when one lock fails

**10 · System design › Fundamentals · Lesson 14** · ~85 min · Level: Core · Prerequisites: [TLS and HTTPS](../../02-core-cs/03-networking/06_tls_and_https.md), [HTTP](../../02-core-cs/03-networking/05_http.md), [lesson 13 — Observability](13_observability.md) · updated: 2026-12-26

> **Assignment:** [SD-14 · Sharing documents between companies without leaking one](../03-assignments/SD-14_security_fundamentals.md).

## What you'll learn

- Separate **authentication** (who are you?) from **authorisation** (may you do this?), and put each check in the right place.
- Choose between **server-side sessions** and **JWTs**, with the revocation problem in mind.
- Draw the **OAuth 2 / OpenID Connect** login with PKCE, and say what each message protects against.
- Model permissions with **roles**, **attributes** and **relations**.
- Isolate **tenants** in several layers, encrypt data, and manage **keys and secrets**.
- Run a small **threat model** with STRIDE, using the current OWASP Top 10 as a checklist.

This lesson is a designer's view and strictly defensive: it teaches what to build, not how to attack. A full cybersecurity track comes later in the course.

## Big picture

Think of a hotel. At reception you show your passport: the hotel checks *who you are*. You get a key card that opens your room and the pool, but not the other rooms: it defines *what you may do*. The card stops working on the day you leave. Valuables are in a safe, so a thief who gets into the room still has a problem. Cameras record who walked where. No single measure is perfect. Together they work.

| Hotel | System | Question |
|---|---|---|
| passport check | authentication | Who are you? |
| what the card opens | authorisation | May you do this, to *this* object? |
| card that expires | session or token | How long do we believe it? |
| safe | encryption | What does a thief get? |
| camera recordings | audit log | What happened, and can we prove it? |

This idea of independent layers is called **defence in depth**. The question to ask in every design review is: *if this control fails, what stops the damage?* Its partner is **least privilege**: every person and every program gets only the rights it needs, only for as long as needed.

**Running example.** *Paperlane* is an online service in which small companies write invoices and collect receipts. It has 20,000 customer companies with 200,000 users, a web app, a mobile app, and an interface for external accounting tools. Traffic: 100 requests per second on average, 300 at peak. Every company is a **tenant**: it shares the software with the others and must never see their data.

## 1. Authentication: proving who you are

There are three kinds of proof, called **factors**: something you *know* (a password), something you *have* (a phone, a security key), something you *are* (a fingerprint). **Multi-factor authentication** (MFA) asks for two different kinds, so that a stolen password alone is useless.

**Passwords.** Never store the password. Store a **salted hash** computed by a deliberately slow function. *Hash*: easy to compute, practically impossible to reverse. *Salt*: a random value per user, so equal passwords give different hashes. *Slow*: checking one login may take 50 ms, while guessing billions becomes expensive. OWASP recommends [Argon2id](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html) with at least 19 MiB of memory and 2 passes. Fast functions such as SHA-256 alone are wrong here.

Password *rules* have changed as well. The current [NIST guideline](https://pages.nist.gov/800-63-4/sp800-63b.html) (SP 800-63B, revision 4) asks for length (15 characters if the password is the only factor, 8 with a second one) and a check against lists of leaked passwords. It forbids "one capital letter, one digit" rules and regular forced changes, because both lead to `Summer2026!`.

**Passkeys** replace the password with a key pair. The private key stays with the user's devices, the server only stores the public key. The browser uses a passkey only on the real domain, so a fake login page gets nothing. This makes passkeys **phishing-resistant**, which codes by SMS are not. For a new system, offer passkeys first and a password plus second factor as the fallback.

**The best password table is the one you don't have.** Paperlane lets an identity provider do the login (section 3) and concentrates on section 4.

**401 or 403?** `401 Unauthorized` means "I don't know who you are, log in". `403 Forbidden` means "I know you, and the answer is no". For objects of *another tenant* answer `404`: even "this invoice exists" is information.

## 2. Sessions or JWTs: remembering the login

HTTP forgets everything between two requests, so each request must carry a proof of the login.

**Server-side session.** After the login the server creates a long random ID and stores "ID → user, tenant, expiry" in a shared store such as Redis. The browser gets the ID in a cookie. The ID itself means nothing.

**JWT** (JSON Web Token, say "jot"). The server writes the facts into the token itself and signs it. Decoded, its middle part looks like this:

```json
{
  "iss": "https://login.paperlane.example",
  "sub": "user-4711",
  "aud": "invoices-api",
  "exp": 1798276800,
  "tenant": "acme",
  "role": "manager"
}
```

`iss` is the issuer, `sub` the user, `aud` the service it is meant for, `exp` the expiry time. Every service with the issuer's public key can check the **signature** without asking anybody. The content is signed, *not encrypted*: everybody who holds the token can read it.

| | Server-side session | JWT |
|---|---|---|
| Check | one lookup, about 0.5 ms in the data centre | a signature check on the CPU, no network |
| **Log out, block a user** | delete the entry, works **at once** | valid until it expires |
| Change of a role | visible at once | visible with the next token |
| Fits | one application and its own browser app | many services, other companies, short lifetimes |
| Breaks first | the session store is down, nobody is logged in | a stolen token, or a signing key that leaks |

The usual argument for JWTs is "no lookup, so it scales". Do the arithmetic: Paperlane has 300 requests per second at peak, and one Redis node handles about 100,000 simple operations per second. The lookup is not a problem, and instant logout is worth more. **Decision:** a session cookie for Paperlane's own web app. JWTs between services and for partners, valid for **10 minutes**. They are renewed with a **refresh token**, a long-lived secret that is stored on the server side and can be withdrawn. In the worst case, a blocked user keeps access for 10 minutes. If that is too long, check a small list of withdrawn tokens too.

**Handle tokens with care.**
- Cookies: `HttpOnly` (JavaScript can't read it), `Secure` (HTTPS only), `SameSite=Lax` (not sent with most requests that *other* sites trigger). For changing requests, add a CSRF token or check the `Origin` header.
- Don't put tokens into the browser's `localStorage`: any injected script can read them.
- When you check a JWT, accept only the algorithm you expect, and check `iss`, `aud` and `exp` ([RFC 8725](https://www.rfc-editor.org/rfc/rfc8725.html)). Use a maintained library.
- Create a new session ID after each login.

## 3. OAuth 2 and OpenID Connect

A customer wants the accounting tool *Bookwell* to read their Paperlane invoices. The bad old way: give Bookwell the Paperlane password. Then Bookwell can do everything, for ever, and the only way to stop it is a new password.

**OAuth 2** solves this **delegation**: Bookwell gets its own **access token**, limited to a **scope** (`invoices.read`), with an expiry, and the customer can withdraw it. **OpenID Connect** (OIDC) is a thin layer on top that adds **login**: if the client asks for the scope `openid`, it also receives an **ID token**, a JWT that says who logged in and when.

| Role | Here | Job |
|---|---|---|
| Resource owner | the customer | owns the data, gives consent |
| Client | Bookwell | wants access |
| Authorisation server | Paperlane's login service | asks the customer, issues tokens |
| Resource server | Paperlane's invoice API | checks the access token, returns data |

The recommended flow is the **authorisation code flow with PKCE** ("pixy", proof key for code exchange):

```mermaid
sequenceDiagram
    actor U as Customer (browser)
    participant B as Bookwell (client)
    participant A as Login service
    participant I as Invoice API
    U->>B: connect my Paperlane account
    B->>B: create random verifier and state
    B-->>U: redirect with hash of verifier, state, scopes
    U->>A: opens the login page
    A->>U: login, second factor, "allow read access?"
    A-->>U: redirect back with a one-time code and state
    U->>B: code and state
    B->>B: compare state with the stored one
    B->>A: code and the original verifier
    A->>A: hash the verifier and compare
    A-->>B: access token, refresh token, ID token
    B->>I: GET /invoices with the access token
    I-->>B: invoices of this customer
```

Why so complicated? Each step stops one attack:
- **The code, not the token, travels through the browser.** URLs end up in histories and logs. A code is valid once, for seconds.
- **PKCE:** somebody who catches the code can't use it, because they don't know the *verifier*. The login page has only seen its hash.
- **`state`** ties the answer to the browser that started the flow. Otherwise an attacker could slip *their* code into *your* session.
- **Exact redirect addresses:** the login service sends codes only to addresses that Bookwell registered before.

| Who asks for a token? | Flow |
|---|---|
| Any app with a user in front of it (web, mobile) | authorisation code **with PKCE** |
| A program without a user (nightly job) | client credentials |
| A TV or a command line without a comfortable keyboard | device code |
| Old "implicit" flow, or an app that asks for the user's password | don't use |

The current security rules are in [RFC 9700](https://www.rfc-editor.org/rfc/rfc9700.html) (2025): PKCE is mandatory for apps that can't keep a secret and recommended for all others. For apps that run in the browser, [RFC 10017](https://www.rfc-editor.org/rfc/rfc10017.html) (August 2026) describes the **backend for frontend**: a small server of your own holds the tokens, and the browser only has a session cookie. *OAuth 2.1*, which merges these rules into one document, is still a draft as of December 2026.

**The classic confusion:** an access token says "the holder may read invoices". It doesn't prove to *Bookwell* who the user is. For login, use the ID token.

## 4. Authorisation: roles, attributes, relations

| Model | A rule looks like | Good for | Weak when |
|---|---|---|---|
| **RBAC** (role-based) | "managers may approve invoices" | few, stable job roles | exceptions: roles multiply ("manager-without-payroll-Berlin") |
| **ABAC** (attribute-based) | "approve if amount ≤ your limit **and** you didn't write it yourself" | conditions on data, time, place | many rules, hard to answer "who can see this?" |
| **ReBAC** (relationship-based) | "you may read it because it is in a folder shared with your group" | sharing, folders, social graphs | needs a graph lookup |

Paperlane combines them: roles for the coarse question, attributes for the fine one.

| Action | Clerk | Manager | External accountant |
|---|---|---|---|
| Create an invoice | yes | yes | no |
| Approve an invoice | no | up to 10,000 €, not their own | no |
| Read invoices | own company | own company | only companies that invited them |

**Where do you check?** In the **service that owns the data**, on every request. The gateway may check that a token is valid. The app may hide the "approve" button, but that is comfort, not security: anybody can send the request by hand.

**Check the object, not only the action.** The most common serious mistake looks like this: the code checks "is logged in" and "may read invoices", then loads `/invoices/1043`, and nobody asks whether invoice 1043 belongs to this user's company. Broken access control has been number 1 on the OWASP list since 2021. **Deny by default:** no rule, no access. A forgotten rule must produce a support call, not a leak.

## 5. Keeping tenants apart

| Model | Isolation | Cost and effort | Fits |
|---|---|---|---|
| **Own database per tenant** ("silo") | strong; own backup, own key | highest; 20,000 migrations per change | few, large or regulated customers |
| **Own schema per tenant** ("bridge") | medium | medium; thousands of schemas get slow | dozens to hundreds |
| **Shared tables with `tenant_id`** ("pool") | depends on every query | lowest | many small customers |

With 20,000 small companies Paperlane takes shared tables, and offers a separate database to a few big customers. Now one forgotten `WHERE tenant_id = …` leaks data. So the database filters a second time, with **row-level security** (PostgreSQL syntax):

```sql
ALTER TABLE invoices ENABLE ROW LEVEL SECURITY;
ALTER TABLE invoices FORCE ROW LEVEL SECURITY;   -- also for the table's owner
CREATE POLICY same_tenant ON invoices
    USING (tenant_id = current_setting('app.tenant_id')::uuid);

-- the application, at the start of each transaction:
SET LOCAL app.tenant_id = '00000000-0000-0000-0000-000000000042';
```

A query without the filter now returns only the current tenant's rows. If the setting is missing, it fails. Four more rules:
- The tenant comes from the **session or token**, never from the URL or the request body.
- Put the tenant into *everything* shared: cache keys (`acme:invoice:1043`), object paths, search filters, queue messages, log lines.
- Limit requests per tenant ([lesson 11 — Rate limiting](11_rate_limiting.md)). One customer's nightly import must not slow down the others: the **noisy neighbour** problem.
- Run an automatic test that logs in as tenant A and asks for objects of tenant B on every endpoint. Everything except 404 breaks the build.

## 6. Encryption, keys and secrets

**In transit** means TLS on every connection, also inside your own network; the [TLS lesson](../../02-core-cs/03-networking/06_tls_and_https.md) explains it, including mutual TLS between services. **At rest** has layers, and each protects against something different:

| Layer | Protects against | Doesn't protect against |
|---|---|---|
| Disk or storage encryption | a stolen disk, a disk that wasn't wiped | anybody who can query the database |
| Encryption of single fields by the application (bank account, tax number) | a copied database, a curious administrator | a hacked application, which has the key |
| Hashing (passwords) | everybody, the original can't be recovered | weak passwords |

"The database is encrypted" is a good start and a weak answer: the most likely thief comes through the application, and for the application everything is decrypted.

**Key management.** Whoever has the key has the data, so the key must not lie next to it. The standard solution is **envelope encryption** with a **key management service** (KMS):

```mermaid
flowchart LR
    K["KMS<br/>holds the tenant key,<br/>never gives it out"] -- "encrypts and decrypts" --> D["Data key<br/>one per file or record group"]
    D -- encrypts --> F["Receipt file<br/>in object storage"]
    D -- "stored in wrapped form" --> M["Next to the file"]
```

Each file gets its own random *data key*. The KMS encrypts ("wraps") this data key with the *tenant key*, which never leaves the KMS. Advantages: large files don't travel to the KMS; every use of the tenant key is logged; to rotate the tenant key you re-wrap small data keys instead of re-encrypting terabytes; and deleting the tenant key makes all files of a former customer unreadable, copies in backups included.

**Secrets** are the passwords and keys that programs use. In order of preference:
1. **No secret at all:** the platform gives each service an identity and short-lived credentials (workload identity).
2. **A secrets manager:** encrypted, access per service, logged, rotated automatically.
3. Never: source code, container images, chat messages, tickets. A secret that was in Git once counts as public. **Rotate it**, deleting the line is not enough.

## 7. The OWASP Top 10 as a checklist

[OWASP](https://top10.owasp.org/2025/) publishes the most critical risks of web applications. The current edition is from **2025**. New compared with 2021 are number 10 and the wider view of the supply chain at number 3.

| # | Risk | What a designer does about it |
|---|---|---|
| 1 | Broken access control | object-level checks in the service, deny by default, cross-tenant tests |
| 2 | Security misconfiguration | everything from reviewed templates; no default passwords, no public buckets |
| 3 | Software supply chain failures | few dependencies, fixed versions, scans, protected build system |
| 4 | Cryptographic failures | TLS everywhere, KMS, no home-made cryptography |
| 5 | Injection | parameterised queries; output escaped by the template engine |
| 6 | Insecure design | a threat model *before* the code (section 9) |
| 7 | Authentication failures | passkeys or MFA, login limits, an identity provider |
| 8 | Software or data integrity failures | signed builds and updates, signed webhooks |
| 9 | Logging and alerting failures | an audit log, and alerts that somebody reads |
| 10 | Mishandling of exceptional conditions | if a check fails with an error, the answer is *no* ("fail closed") |

Number 10 is a design question in disguise. If the permission service times out, do you let the request through or not? For money and private data: refuse. For a public article: let it pass.

## 8. Audit logs

An **audit log** answers "who did what to which object, when, and was it allowed?". It is not the debug log of [lesson 13](13_observability.md). Debug logs may be sampled and deleted after 30 days. An audit log must be **complete**, **protected against changes** and kept as long as the law or the contract says.

Record at least: time, actor (person or program, and on whose behalf), tenant, action, object ID, result (allowed or denied), source address, trace ID. Never record passwords, tokens or whole documents. Write the events to a separate, append-only store in another account, to which the application can add but which it can't change. And watch it: 500 downloads by one user in ten minutes deserve an alert.

## 9. Threat modelling with STRIDE

A **threat model** is a structured conversation about [four questions](https://www.threatmodelingmanifesto.org/): What are we working on? What can go wrong? What are we going to do about it? Did we do a good enough job? One hour with a whiteboard, before the code exists, is the cheapest security measure of all.

**Step 1: draw the system with its trust boundaries**, the places where data comes from somebody you trust less. Our example is Paperlane's receipt upload. Arrows 1 and 2 cross the boundary, so they get the closest look:

```mermaid
flowchart LR
    U["User's browser<br/>NOT TRUSTED"]
    subgraph app["Paperlane, inside the trust boundary"]
        A["Receipt API"]
        Q["Quarantine bucket"]
        W["Scanner<br/>no internet access"]
        C["Clean bucket"]
        D[("Database")]
    end
    U -- "1 ask for upload" --> A
    U -- "2 upload with signed URL" --> Q
    A --> D
    Q -- "3 new file" --> W
    W -- "4 if harmless" --> C
    W -- "5 result" --> D
```

**Step 2: walk through the six letters.** STRIDE is a memory aid from Microsoft:

| Letter | Threat | At the receipt upload | Countermeasure |
|---|---|---|---|
| **S** | Spoofing: pretending to be somebody else | upload in the name of a colleague | session cookie, MFA; the user comes from the session |
| **T** | Tampering: changing data | the file is swapped after the scan | users can write only to quarantine; the scanner copies and stores the file's hash |
| **R** | Repudiation: "it wasn't me" | "I never uploaded that receipt" | audit event with user, time and hash |
| **I** | Information disclosure | guessing the address of another company's receipt | private bucket, object check, signed URL for 60 seconds |
| **D** | Denial of service | 10 GB files, 100,000 files | size limit in the signed URL, quota per tenant, time limit in the scanner |
| **E** | Elevation of privilege: gaining more rights | a manipulated PDF takes over the scanner | sandbox without internet, rights for two buckets only, patched libraries |

**Step 3: decide.** For each threat: *remove* it (do we need uploads of HTML files at all?), *reduce* it, *hand it over* (a provider scans the files), or *accept* it, in writing and with a name. Order by likelihood × damage. Repeat when the design changes.

## Visualize it

One request, "approve invoice 1043", on its way through the layers. Each layer assumes that the one before has failed.

```mermaid
flowchart TD
    R["POST /invoices/1043/approve"] --> T["TLS and rate limit"]
    T --> N{"Valid session?"}
    N -- no --> E1["401 log in"]
    N -- yes --> Z{"May this role approve?"}
    Z -- no --> E2["403 forbidden"]
    Z -- yes --> O{"Invoice of the same tenant?"}
    O -- no --> E3["404 not found"]
    O -- yes --> L{"Within limit and not own invoice?"}
    L -- no --> E4["403 forbidden"]
    L -- yes --> DB["Update, filtered again<br/>by row-level security"]
    DB --> AU["Audit event"]
```

**Reading the diagram:** authentication happens once, at the top. Authorisation happens three times: for the action, for the object, for the amount. Refusals are written to the audit log as well (not drawn). If a developer forgets the third diamond, row-level security still stops the leak.

## Common mistakes

- **Checking permissions only in the user interface.** A hidden button protects nothing. Check in the service.
- **Trusting an ID from the request.** `tenant_id` or `user_id` in the body is a wish, not a fact. Take both from the session.
- **JWTs that live for a day.** They can't be withdrawn. Use minutes plus a refresh token, or a session.
- **Secrets inside a JWT.** It is signed, not encrypted.
- **Using an access token as proof of login.** That is the job of the ID token.
- **Building your own login or cryptography.** Use an identity provider, a maintained library and a KMS.
- **"It's in the private network, so it's safe."** One hacked service then reaches everything. Authenticate calls between services too.
- **Encryption as the answer to everything.** It doesn't help against a logged-in user with too many rights.

## Interview corner

**Q1. Sessions or JWTs for a web application?**

<details><summary>Answer</summary>

For one application with its own frontend I take server-side sessions in a shared store: logout and blocking work at once, and the lookup costs about half a millisecond. JWTs pay off when many services or other companies must check the identity without calling us. Then I keep them short, 5 to 15 minutes, with a refresh token that can be withdrawn. I name the price: until it expires, a stolen or outdated JWT is valid.
</details>

**Q2. What does PKCE protect against?**

<details><summary>Answer</summary>

Against a stolen or injected authorisation code. The client creates a random verifier and sends only its hash with the login request. When it exchanges the code, it must show the verifier itself. Somebody who intercepts the code from the redirect doesn't have it. It was invented for mobile apps, which can't keep a client secret, and is now recommended for all clients.
</details>

**Q3. How do you make sure that one tenant never sees another tenant's data?**

<details><summary>Answer</summary>

Several layers. The tenant comes from the session. The data access layer adds the filter to every query, and row-level security in the database adds it again. Cache keys, search queries, file paths and messages carry the tenant. An automatic test tries cross-tenant access on all endpoints. Customers with special demands get their own database and key. And the audit log would show an accident.
</details>

**Q4. A database backup was stolen. How bad is it?**

<details><summary>Answer</summary>

That depends on the layers. If the backup is encrypted and the key is in a KMS, the thief has nothing as long as they have no KMS access. If only the original disk was encrypted, the backup may be plain text. Fields encrypted by the application stay protected, passwords are salted slow hashes. Then the process: check the KMS and audit logs, rotate keys and all secrets that were in the database, end all sessions, inform customers and authorities within the legal deadlines.
</details>

**Q5. The permission service is down. What does your system do?**

<details><summary>Answer</summary>

By default it refuses: fail closed. To make this rare I run the service redundantly and cache recent answers for a short time, say 30 seconds, so a short failure isn't visible. For harmless public content I may decide to let requests pass, but that is a decision per endpoint, written down. "Allow on error" by accident is number 10 on the current OWASP list.
</details>

**Q6. How do services authenticate to each other?**

<details><summary>Answer</summary>

Each service has its own identity from the platform, not a shared password. Either mutual TLS with short-lived certificates (often through a service mesh) or signed short-lived tokens with an audience. The receiver also checks *whether this service* may call this endpoint. If the call is made on behalf of a user, the user's identity is passed on, so that the last service can still check the object.
</details>

## Exercises

### Exercise 1 — 401, 403 or 404? (easy)

Choose the answer: (a) the session has expired; (b) a clerk tries to approve an invoice of their own company; (c) a manager opens an invoice of another tenant; (d) the permission service doesn't answer in time.

<details><summary>Solution</summary>

- (a) **401**: we no longer know who it is.
- (b) **403**: known, not allowed. The clerk may know that the invoice exists.
- (c) **404**: don't confirm that the invoice exists. Write an audit event.
- (d) **503** (temporarily unavailable), and **no** access. It isn't the user's fault, so 403 would be misleading.
</details>

### Exercise 2 — how long is too long? (medium)

An employee is dismissed at 14:00 and their account is blocked at once. What can they still do, and until when, with (a) server-side sessions; (b) JWTs valid for 24 hours; (c) JWTs valid for 10 minutes with a refresh token? How many token renewals per second does (c) cause with 20,000 active users?

<details><summary>Solution</summary>

- (a) Nothing, if blocking the account also deletes its sessions. The next request gets 401.
- (b) Everything, until 24 hours after the last login. This is the design to avoid.
- (c) Until 14:10 at the latest. The renewal at the login service is refused.

Renewals: 20,000 ÷ 600 s = **about 33 per second**. Harmless. Shorter lifetimes are affordable: with 2 minutes it would be 167 per second.
</details>

### Exercise 3 — model the permissions (medium)

A clinic network needs these rules: nurses read the records of patients on their own ward; doctors read and write records of patients they treat; in an emergency a doctor may open any record, but must give a reason. Which model do you use for each rule? What must be logged?

<details><summary>Solution</summary>

- **Role plus attribute:** role nurse, and `record.ward == nurse.ward`. The ward changes with the shift, so read it from the duty system, not from a token of this morning.
- **Relation:** `doctor – treats – patient`. The role "doctor" alone would open all records.
- **Emergency access** ("break glass"): allowed for the role doctor, for a limited time, with a reason that must be typed in. It triggers a message to the data protection officer, who checks each case.
- **Log:** every read, not only changes, with person, patient, rule that allowed it, and the reason for emergency access. Patients may ask who opened their record.
</details>

### Exercise 4 — threat model for a password reset (hard)

Do STRIDE for "I forgot my password": the user enters an e-mail address, gets a link, opens it, and chooses a new password. Find one threat and one countermeasure per letter.

<details><summary>Solution</summary>

| | Threat | Countermeasure |
|---|---|---|
| **S** | somebody with access to old e-mails uses an old link | valid once and for 15 minutes; if MFA is on, ask for it too |
| **T** | the user ID in the link is changed | the link contains only a long random token; the server knows whose it is |
| **R** | "I didn't change my password" | audit event, and an e-mail "your password was changed" |
| **I** | the page says "unknown address", so anybody can test who is a customer | the same answer, after the same time, for every address; store only a hash of the token |
| **D** | thousands of reset mails to one person | limit per address and per source |
| **E** | an attacker stays logged in after the owner has reset the password | the reset ends all sessions and refresh tokens |

The weakest point remains the mailbox. That is why passkeys and a second factor are worth more than a perfect reset page.
</details>

## Recap

- Authentication asks who you are, authorisation asks whether you may do this to *this* object. Check the second one in the service, on every request, and deny by default.
- Sessions can be ended at once; JWTs can be checked without a lookup. Keep JWTs short.
- OAuth 2 delegates access, OpenID Connect adds login. Use the authorisation code flow with PKCE.
- Combine roles, attributes and relations. Isolate tenants in at least two layers.
- Encrypt in transit and at rest, keep keys in a KMS, and prefer short-lived credentials to stored secrets.
- Draw the trust boundaries and walk through STRIDE before you build.

## Go deeper

- [OWASP Top 10:2025](https://top10.owasp.org/2025/) — each risk with examples, prevention and references.
- [OWASP Cheat Sheet Series](https://cheatsheetseries.owasp.org/) — short, practical rules for sessions, passwords, secrets, multi-tenancy and more.
- [RFC 9700 — Best Current Practice for OAuth 2.0 Security](https://www.rfc-editor.org/rfc/rfc9700.html) — the current rules for OAuth clients and servers, with the attacks behind them.
- [OpenID Connect Core 1.0](https://openid.net/specs/openid-connect-core-1_0.html) — the login layer: ID token, claims and flows.
- [PostgreSQL — Row security policies](https://www.postgresql.org/docs/current/ddl-rowsecurity.html) — the second lock for shared tables, with its exceptions.
- [Threat Modeling Manifesto](https://www.threatmodelingmanifesto.org/) — the four questions, and the values behind good threat modelling.

**Next:** [lesson 15 — Storage and data platforms](15_storage_and_data_platforms.md).
