# SD-14 · Sharing documents between companies without leaking one

**Lesson:** [14 — Security fundamentals](../01-fundamentals/14_security_fundamentals.md) · ~60 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** You design the security of a service in which companies store and share documents. All customers use the same installation.

| Assumption | Value |
|---|---|
| Customers (tenants) | 5,000 companies with 1 million users in total |
| Documents | 200 million, 2 MB on average |
| Opening a document | 700 per second on average, 2,000 at peak |
| Folder pages | 500 per second at peak, each lists 50 documents |

People share a document with a colleague, with a group ("Finance"), or with a **guest** from another company. Large customers bring demands: their employees log in through the company's own identity provider, they want to control the encryption key, and their auditors ask "who opened this contract in March?".

Targets:
- **Isolation:** a bug in one query must not show documents of another tenant.
- **Revocation:** when an administrator removes a person, that person can't open anything after at most **60 seconds**.
- **Speed:** a permission check adds at most 20 ms at p99, also for a folder page with 50 documents.
- **Audit:** every opening, sharing and permission change is kept for one year and can't be altered, not even by your own administrators.

**Deliver:**
- how users, guests and other programs prove who they are;
- the permission model, as tables or as relations, with the check for "may Ana open document 17?";
- the layers that separate the tenants, and how you test them;
- how a file travels from the store to the browser;
- keys: which exist, who holds them, how they are rotated;
- the audit log;
- a STRIDE table for one feature: **sharing with a guest by link**.

**Rubric — a strong answer:**

- [ ] Uses OpenID Connect for login, one configuration per tenant, authorisation code flow with PKCE, and multi-factor login for users without a company identity provider.
- [ ] Meets the 60 seconds: short-lived tokens **and** a check of the current state, not a JWT that is valid for a day.
- [ ] Models permissions on the *document* (user, group, guest) in addition to roles, denies by default, and checks in the service, not in the browser.
- [ ] Computes the check load (25,000 checks per second from folder pages) and answers with a batch check and a short cache.
- [ ] Isolates tenants in more than one layer: tenant from the session, row-level security, tenant in cache keys and object paths, automatic cross-tenant tests.
- [ ] Serves files through a signed URL that lives about a minute, after a permission check.
- [ ] Explains envelope encryption with one key per tenant, and what happens when a customer withdraws its key.
- [ ] Designs an append-only audit log with its size (about 13 TB per year) and separate access rights.
- [ ] Fills the STRIDE table with concrete countermeasures, not with "use encryption" six times.

**Hints**

<details><summary>Hint 1</summary>

Roles alone can't express "Ana may read *this* contract". Try sentences of the form *who – relation – what*: "group Finance is viewer of folder 9", "Ana is member of group Finance", "document 17 is in folder 9". Which path answers the question?
</details>

<details><summary>Hint 2</summary>

If the access token contains the permissions, when does the service learn that they changed? Which part can be ten minutes old, and which part must be looked up?
</details>

<details><summary>Hint 3</summary>

Imagine a developer forgets `WHERE tenant_id = …` in one query on a Friday evening. Name every layer of your design that still stops the leak.
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Numbers.** 200 M × 2 MB = 400 TB in object storage. Folder pages need 500 × 50 = 25,000 permission checks per second. Audit: 700 openings/s × 10⁵ s × 500 bytes = 35 GB per day, about 13 TB per year.
2. **Login.** The service is an OpenID Connect client. For each tenant it stores issuer and client ID; the e-mail domain selects the tenant's identity provider. Small tenants use the built-in login with passkeys or password plus second factor. The browser only gets a session cookie (`HttpOnly`, `Secure`, `SameSite=Lax`); tokens stay on the server. Programs use the client credentials flow with their own identity and narrow scopes.
3. **Revocation in 60 seconds.** Sessions live in a shared store. Removing a user deletes the sessions and increases a "permissions version" of the tenant. Services cache permission answers for at most 30 seconds, together with that version. The identity provider also tells us about removed employees (automatic provisioning), and every session must be confirmed there again after some hours.
4. **Permission model.** Relations: `(document 17, parent, folder 9)`, `(folder 9, viewer, group Finance)`, `(group Finance, member, Ana)`. The check walks from the document upwards until it finds Ana or gives up: no path means *no*. Tenant roles (administrator, member, guest) decide about settings, not about contents. Google's Zanzibar works with such relations.
5. **Fast enough.** A folder page sends **one** request with 50 document IDs. Most of them inherit from the same folder, so the answer needs a few lookups in memory instead of 50 round trips of 0.5 ms.
6. **Isolation in layers.**
   - The tenant ID comes from the session, never from the URL or the body.
   - The data access library sets the tenant for each transaction; **row-level security** in the database filters again.
   - Cache keys, search filters and object paths start with the tenant ID; each message in a queue carries it.
   - A test logs in as tenant A and requests every endpoint with IDs of tenant B: the only accepted answer is 404. It runs before each release.
   - Very large or regulated customers get their own database, with the same code.
7. **Delivering a file.** App → API: permission check, audit event, then a signed URL for exactly this object, valid for 60 seconds. The bucket is private. Active content (HTML, SVG) is sent from a separate domain as a download.
8. **Keys.** Each document has its own data key. The tenant key in the key management service encrypts ("wraps") the data keys: 200 M × 200 bytes = 40 GB of wrapped keys in the database. Rotation: new documents use the new tenant key version, old data keys are re-wrapped in the background, no file is re-encrypted. A customer may hold the tenant key in its own service. If it withdraws the key, its documents become unreadable, for us too. Say this clearly in the contract.
9. **Audit log.** Who, what, which document, when, from where, allowed or denied. Written before the URL is issued. A stream copies the events into storage with a write-once lock in a separate account, to which application administrators have no access. Tenants can search their own events.
10. **STRIDE for "share with a guest by link".**

| Threat | Example | Countermeasure |
|---|---|---|
| Spoofing | somebody else opens the forwarded link | the link is only an invitation; the guest confirms the e-mail address or logs in |
| Tampering | "viewer" changed to "editor" in the request | the server stores the right; the link contains only a random ID |
| Repudiation | "I never shared that" | audit event with user, time, guest and right |
| Information disclosure | the link lands in a search engine or a chat preview | login required, expiry date, no document title on the public page |
| Denial of service | thousands of invitations as spam | limit per user and tenant |
| Elevation of privilege | a guest reaches the folder above | relation on the document only, checked for each object |

Trade-offs to mention:
- shared tables with several safety layers (cheap, 5,000 tenants) against one database per tenant (stronger, 5,000 migrations);
- a central permission service (one consistent answer) against rules in each service (faster, drifts apart);
- customer-held keys (trust, sales argument) against availability: their key service is now part of your request path.
</details>

**More practice:**

- [Zanzibar: Google's Consistent, Global Authorization System](https://research.google/pubs/zanzibar-googles-consistent-global-authorization-system/) — permissions as relations, at a very large scale.
- [OWASP — Multi-tenant security cheat sheet](https://cheatsheetseries.owasp.org/cheatsheets/Multi_Tenant_Security_Cheat_Sheet.html) — a checklist for the isolation layers.
- [OWASP — Threat modeling cheat sheet](https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html) — how to repeat the STRIDE exercise for your own project.
