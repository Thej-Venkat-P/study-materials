# DP-04 · Collaborative editor: a hundred people typing into one text

**Combines:** [07 — Partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md) · [08 — Consistency and consensus](../01-fundamentals/08_consistency_cap_and_consensus.md) · [09 — Queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md) · [12 — Resilience](../01-fundamentals/12_resilience_patterns.md) · Full design problem · Difficulty: hard · ~60 min · updated: 2026-12-26 · [how to use the assignments](assignments.md)

> Holding millions of connections, reconnecting them after a failure and showing who is online are solved in the [chat case study](../02-case-studies/05_chat_and_messaging.md). New here: messages in a chat stand one below the other, but **edits change the same text at the same time**, and all screens must end up equal.

**Prompt.** Design an online editor in the style of Google Docs. Several people open one document and see each other's typing and cursors live. Everybody can look at older versions and restore them.

| Assumption | Value |
|---|---|
| Daily active users | 10 million, all over the world; each has a document open for 2 hours per day |
| People in an open document | 1.5 on average, at most 100 (Google Docs also [allows 100](https://support.google.com/a/users/answer/9305685)) |
| Typing at the busiest moment | 10 % of the open sessions |
| Edits | a typing client sends 2 small batches per second, 100 bytes each |
| Documents | 1 billion stored, 50 KB of text each |

Targets:
- **Own typing** appears at once, without waiting for the network.
- **Others** see it within **300 ms** (95 %, same region).
- **Convergence:** when typing stops, all screens show exactly the same text.
- **Safety:** an edit that the server has confirmed survives the crash of any one machine.
- **History:** every state of the last 30 days can be restored; later, one state per 10 minutes of editing is enough.
- **Interruptions:** a user can continue typing without a connection, at least for an hour.

**Deliver:**
- requirements and estimates, and what they decide;
- the messages between browser and server, and the data model;
- one diagram with the path of a key press;
- deep dives: merging simultaneous edits, order and safety on the server, history and cursors;
- failure modes and trade-offs.

## Rubric

Tick what your answer contains. All basics and most of "solid" is a good interview answer.

**Basics**
- [ ] Estimates open connections, edits per second and the size of the edit log, with units.
- [ ] Sends small edits over an open two-way connection (WebSocket), not the whole document.
- [ ] Shows with an example why sending positions without adjustment gives different texts.
- [ ] Names operational transformation or CRDTs, and explains one of them in plain words.

**Solid**
- [ ] Applies the user's own edits immediately and confirms them later.
- [ ] Lets one server at a time decide the order of the edits of a document, and partitions by document.
- [ ] Confirms an edit only after it is stored safely, and recognises repeated edits after a reconnect.
- [ ] Stores a log of edits plus regular snapshots, and uses both for opening and for history.
- [ ] Treats cursors as short-lived data: never stored, dropped first under load.

**Strong**
- [ ] Compares OT and CRDTs for *this* product and says when the decision would change.
- [ ] Prevents two servers from ordering the same document during a failover.
- [ ] Adds up a time budget for the 300 ms, and detects screens that have silently drifted apart.

## Hints

<details><summary>Hint 1 — a nudge</summary>

The text is `CAT`. Ana inserts `H` at position 1. At the same moment, Ben deletes the character at position 2, the `T`. Now each receives the other's edit and applies it literally. What does each of them see? (Positions start at 0.)
</details>

<details><summary>Hint 2 — who is first?</summary>

Two edits cross each other in the network. Neither browser can know which came "first". Who could decide it for everybody? How much work is that for a single document with 100 people?
</details>

<details><summary>Hint 3 — half a million edits per second</summary>

You can't update a database row for every key press. But a server that holds 10,000 documents may write the edits of all of them together, every 20 ms. What has to happen before it says "confirmed"?
</details>

<details><summary>Hint 4 — the key idea</summary>

The document is not the text. The document is an **ordered list of edits**; the text is what you get by playing them. If all agree on the list, all have the same text, and history is free. The rest is adapting edits that were written against an older state.
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average, decimal units)

| Quantity | Calculation | Result |
|---|---|---|
| Open sessions | 10 M × 2 h ÷ 24 h | 830,000 on average, **2.5 million at peak** |
| Connection servers | 2.5 M ÷ 200,000 = 12.5, plus 25 % | 16 |
| Open documents | 2.5 M ÷ 1.5 | 1.7 million at peak |
| Edit batches | 2.5 M × 10 % × 2 per second | **500,000/s at peak** |
| Document servers | 1.7 M ÷ 10,000 documents (about 1 MB of memory each) | 167, plus 25 % = **209** |
| Edit log | 167,000/s on average × 100 bytes × 10⁵ s | **1.7 TB per day** before copies |
| All texts | 1 billion × 50 KB | 50 TB |
| Busiest document | 100 people × 2 batches; each goes to 99 others | 200/s in, **19,800/s out** |

What the numbers decide:
- 500,000 writes per second don't fit on relational nodes with a few thousand each. We append to a log, in bundles.
- One month of raw edits (50 TB) is as large as all documents together. Old history must be thinned out.
- Even the busiest document has only 200 edits per second. **One server can order a document easily**; the load consists of many small documents, so we partition by document.

**2. Messages and API**

```text
GET  /v1/docs/{id}                → {snapshot, rev, role, socket_url}
WebSocket, client → server        {edit,   client, n, base_rev, ops:[insert "H" @1]}
                                  {cursor, base_rev, position}
WebSocket, server → client        {ack,    n, rev}
                                  {edit,   rev, author, ops}
                                  {cursor, user, position}
GET  /v1/docs/{id}/history        POST /v1/docs/{id}/restore {rev}
POST /v1/docs/{id}/members        role: view | comment | edit
```

**3. Data model**

| Data | Key | Store |
|---|---|---|
| document: title, owner, newest snapshot | `doc_id` | relational database |
| members and roles | `doc_id, user_id` | relational database |
| edit log: author, client, n, ops, time | `doc_id, rev` (unique) | partitioned, replicated store that is good at appending |
| snapshots: full text at a revision | `doc_id/rev` | object storage |
| cursors, who is here | — | memory of the document server |

**4. High-level design**

```mermaid
flowchart TD
    A["Ana's browser<br/>shows own edit at once"] -->|"1. edit, base_rev 41"| G["Connection server<br/>of Ana"]
    G <-->|"2. edit, 4. ack"| S["Document server<br/>owns this document"]
    S -->|"3. append rev 42"| L[("Edit log<br/>3 copies")]
    S -->|"4. rev 42"| K["Connection server<br/>of Ben"]
    K -->|"5. rev 42"| B["Ben's browser<br/>adapts own open edits"]
    S -->|"every 500 batches"| O[("Snapshots")]
    R["Assignment service<br/>who owns which document"] --> S
    M[("Documents, members")] -->|"roles"| S
    L --> H["History job<br/>thins out old edits"]
    H --> O
```

*Reading the diagram:* there are 16 connection servers and 209 document servers, but each document has exactly one owner. The connection server finds it by `doc_id`.

*Time budget for the 300 ms:* Ana to server 20 ms + waiting for the bundle at most 20 ms + writing 5 ms + collecting messages for Ben at most 100 ms + server to Ben 20 ms = **165 ms**.

**5. Deep dives**

**5.1 Merging simultaneous edits**

The text is `CAT`. Ana inserts `H` at 1, Ben deletes position 2.

- *Literally applied:* Ana has `CHAT`, deletes position 2 and gets `CHT`. Ben has `CA`, inserts `H` and gets `CHA`. The screens differ, and Ana lost the wrong letter.
- *Adjusted:* Ana's side knows that her insert moved everything behind it by one. Ben's "delete 2" becomes "delete 3". Both get `CHA`.

This adjusting is **operational transformation (OT)**: change the position of an edit according to the edits that came before it and that its author had not seen. The alternative is a **CRDT** (conflict-free replicated data type): every character gets a permanent ID, and an edit says "insert after character a17". Positions can't shift, so edits can be merged in any order.

| | OT with a central server | CRDT |
|---|---|---|
| Needs a server that decides the order | yes | no |
| Extra data | none in the text | an ID per character; marks for deleted ones |
| Two long, separate offline histories | slow, each edit is compared with many | good |
| Difficulty | a correct rule for every pair of operations | hidden in a library such as Yjs or Automerge |

*Decision:* OT. We have a server anyway, for permissions and storage, and long separate histories are rare. Google described this choice for Docs in [2010](https://drive.googleblog.com/2010/09/whats-different-about-new-google-docs.html). I would take a CRDT if devices had to work without our server, or if the server must not read the text. Between the two: Figma (2019) lets the server decide the order, and [the last writer wins per property](https://www.figma.com/blog/how-figmas-multiplayer-technology-works/). That is enough for a rectangle's colour, but not for a paragraph.

**5.2 Order and safety**

1. The browser applies the edit and sends it with `base_rev`, the last revision that it knows. While this batch is unconfirmed, further typing is **collected, not sent**. Google's protocol does the same; it limits what must be adjusted, and on slow networks the batches grow by themselves.
2. The document server adjusts the edit against all revisions after `base_rev` and gives it the next number.
3. It appends the edits of all its documents in one bundle every 20 ms: 167 servers × 50 = 8,350 writes per second instead of 500,000.
4. **Only then** it sends the `ack` and passes the edit on. Otherwise a crash could remove text that others have already seen.

*Repeated edits:* after a reconnect the browser sends its unconfirmed batch again. The server finds (`client`, `n`) in the log and only repeats the `ack`.

*Two owners:* the assignment service lends a document to one server for some seconds (a lease). A server that was only frozen may wake up and believe that it is still the owner. So the log accepts each (`doc_id`, `rev`) **once**. The old server's write fails, and it gives up the document.

**5.3 Opening, history, cursors**

- **Opening:** newest snapshot plus the edits after it, at most 500 × 100 bytes = 50 KB. The server also writes a snapshot when the last person leaves.
- **History:** all edits for 30 days. After that, the job merges them into one difference per 10 minutes: up to 1,200 batches of one typing person become one entry.
- **Restoring** revision 30 creates a *new* edit that turns today's text into the old one. Nothing is deleted, and everybody's screen follows normally.
- **Cursors** are positions too, so they are adjusted like edits. Only the newest one counts. The server puts edits and cursors into one message per person every 100 ms: 100 people × 10 = 1,000 messages/s instead of 19,800 for the edits alone. Under load, cursors are dropped first.

**6. Failure modes**

| What breaks | Users see | We do |
|---|---|---|
| document server | others' typing pauses for some seconds, own typing continues | the lease ends, another server loads snapshot and log, browsers send unconfirmed edits again |
| connection server | a short "reconnecting" | connect to another one after a [random wait](../01-fundamentals/12_resilience_patterns.md), ask for all edits after the last `rev` |
| edit log not writable | "not saved yet" | no `ack`; the browser keeps the edits on the device and repeats |
| error in an adjustment rule | screens drift apart silently | compare a checksum of the text at the same `rev`; if it differs, load the server's text and report it |
| permission removed while the document is open | the document closes | the membership change goes to the document server, which ends the session |

**7. Trade-offs to mention:** one owner per document (simple order, a pause of seconds on failure) against no owner (CRDT, more data); bundling costs up to 120 ms but saves most writes and messages; thinned history.
</details>

## Follow-up questions

<details><summary>1. 50,000 employees want to watch while the boss edits the agenda. What now?</summary>

Don't give them editor connections. Viewers get a read-only version: a tree of relay servers passes on one bundle per second, or a CDN serves a fresh snapshot every few seconds. The document server feeds only a handful of relays.
</details>

<details><summary>2. Ana presses "undo". Ben has typed since then. What should disappear?</summary>

Only Ana's last edit. Take its opposite ("delete what I inserted"), adjust it against everything that came later, and send it as a normal new edit. Going back to an old revision would delete Ben's work.
</details>

<details><summary>3. Somebody writes for five hours on a plane. Is OT still fine?</summary>

Usually yes: one large batch is adjusted against five hours of others' edits. It gets slow if both sides have thousands of edits. The authors of [Eg-walker](https://arxiv.org/abs/2409.14252) (2025) report a real document that took 1 hour to merge with OT and 24 ms with their CRDT-based algorithm. Correct is also not the same as sensible: if Ben has deleted the paragraph, show Ana what happened.
</details>

<details><summary>4. How does a comment stay attached to its sentence?</summary>

Store it as a range (start, end) and adjust both ends with each edit, like cursors, but stored. If the whole sentence is deleted, keep the comment in a list "without text" instead of deleting it silently.
</details>

## More practice

- [What's different about the new Google Docs: Making collaboration fast (Google, 2010)](https://drive.googleblog.com/2010/09/whats-different-about-new-google-docs.html) — the protocol, one key press after another.
- [How Figma's multiplayer technology works (2019)](https://www.figma.com/blog/how-figmas-multiplayer-technology-works/) — why a drawing tool can be simpler than a text editor.
- [Collaborative Text Editing with Eg-walker: Better, Faster, Smaller (2025)](https://arxiv.org/abs/2409.14252) — the introduction compares OT and CRDTs clearly.
