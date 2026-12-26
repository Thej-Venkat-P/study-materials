# DP-03 · File sync: the same folder on every device, and nobody's work lost

**Combines:** [07 — Replication and partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md) · [08 — Consistency](../01-fundamentals/08_consistency_cap_and_consensus.md) · [10 — API design](../01-fundamentals/10_api_design.md) · [14 — Security](../01-fundamentals/14_security_fundamentals.md) · [15 — Storage](../01-fundamentals/15_storage_and_data_platforms.md) · Full design problem · Difficulty: hard · ~60 min · updated: 2026-12-26 · [how to use the assignments](assignments.md)

> Millions of open connections are the topic of the [chat case study](../02-case-studies/05_chat_and_messaging.md); reuse its result (about 200,000 connections per server). New here: the **client keeps a full copy and changes it offline**. This is replication with laptops as replicas.

**Prompt.** Design a service in the style of Dropbox. A folder on the user's computer is kept equal on all devices of the user and in the cloud. Folders can be shared with other people.

| Assumption | Value |
|---|---|
| Registered users | 50 million, 10 GB of files each, 2 MB per file on average |
| Active per day | 10 million users, each changes 10 files |
| New data per change | 1 MB on average |
| Receivers per change | 2 other devices on average (own or of colleagues) |
| Devices online at peak | 15 million |
| Upload speed of a user | 20 Mbit/s |

Targets:
- **Speed:** a change of up to 1 MB reaches the other online devices within **5 seconds** (95 %).
- **Large files:** a small edit in a 1 GB file must not send 1 GB again.
- **Safety:** a confirmed change is never lost, and nobody's work is overwritten silently. Old versions and deleted files can be restored for **30 days**.
- **Offline:** a device may be offline for weeks, change files, and catch up later.
- **Sharing:** a person who is removed from a folder can't load anything new from it after **1 minute**.

**Deliver:**
- requirements and estimates, and what they decide;
- the API between client and server, and the data model;
- one diagram, with the path of a change from laptop A to laptop B;
- deep dives: blocks and deduplication, the sync protocol, conflicts, sharing;
- failure modes and trade-offs.

## Rubric

Tick what your answer contains. All basics and most of "solid" is a good interview answer.

**Basics**
- [ ] Estimates storage, changes per second and bandwidth at peak, with units.
- [ ] Separates file contents (blocks in object storage) from metadata (names, versions, block lists in a database).
- [ ] Splits files into blocks named by their hash, and uploads only missing blocks.
- [ ] Informs other devices through an open connection instead of frequent polling, and shows the difference in numbers.

**Solid**
- [ ] Commits metadata **after** all blocks are stored, so that no device sees half a file.
- [ ] Gives every folder tree a numbered list of changes; a device asks "everything after number N".
- [ ] Detects conflicts with the version that the edit was based on, and keeps both versions.
- [ ] Makes a shared folder one object with one history, not a copy per member.
- [ ] Describes the client: finding changes, writing safely, continuing after a crash.

**Strong**
- [ ] Explains how the client tells "deleted here" from "new there".
- [ ] Names the security problem of deduplication across users, and draws the line.
- [ ] Deletes unused blocks without deleting one that somebody is just reusing.

## Hints

<details><summary>Hint 1 — a nudge</summary>

How long does 1 GB take at 20 Mbit/s? And 4 MB? What must the server know about the old file, so that you can send only the difference?
</details>

<details><summary>Hint 2 — catching up</summary>

A laptop returns after three weeks. You could compare all 5,000 files. Or the server keeps a list of changes with increasing numbers. What does the laptop have to remember then?
</details>

<details><summary>Hint 3 — two people, one file</summary>

Ana and Ben both edited version 7 while they were offline. Ana's commit arrives first and becomes version 8. What must Ben's request contain, so that the server can notice the problem?
</details>

<details><summary>Hint 4 — the key idea</summary>

Blocks never change: another content has another hash and is another block. So blocks can be uploaded early, twice, or in any order, without harm. All the difficulty sits in one small step: **replacing the block list of a file, if its version is still the one I started from**.
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average, decimal units)

| Quantity | Calculation | Result |
|---|---|---|
| Changes | 10 M × 10 ÷ 10⁵ | 1,000/s, **3,000/s at peak** |
| Upload | 3,000 × 1 MB × 8 | **24 Gbit/s at peak**, 100 TB per day |
| Download | 2 receivers | 48 Gbit/s at peak |
| Content | 50 M × 10 GB | **500 PB**; 350 PB if deduplication and compression save 30 % (assumed) |
| On disk | 350 PB × 1.5 ([erasure coding](../01-fundamentals/15_storage_and_data_platforms.md): parity pieces instead of full copies), or × 3 (copies) | 525 PB or 1,050 PB |
| Files | 500 PB ÷ 2 MB | **250 billion**, 5,000 per user |
| Metadata | 250 billion × 500 bytes | 125 TB, before copies |
| Asking every 10 s | 15 M ÷ 10 | **1.5 million requests/s** |
| Telling | 3,000 × 2 receivers | 6,000 messages/s |
| Connection servers | 15 M ÷ 200,000 = 75, plus 25 % | 94 |

What the numbers decide:
- Contents and metadata differ by a factor of 4,000 in size. They need different stores.
- 3,000 commits per second are near the limit of one relational node, and 125 TB are far beyond it. Partition the metadata.
- Telling devices is 250 times cheaper than letting them ask.
- 1 GB at 20 Mbit/s takes 400 s, one block of 4 MB takes 1.6 s.

**2. API**

```text
POST /v1/commit         {op_id, namespace, file_id, parent, name, base_rev, blocks:[hash…]}
                        → 200 {rev, seq} | 200 {missing:[hash…]} | 409 {current_rev}
PUT  /v1/blocks/{hash}  the bytes; the server computes the hash again
GET  /v1/changes?namespace=…&after=8123        → entries, has_more
GET  /v1/files/{file_id}/revs/{rev}/blocks/{n} → signed download URL
GET  /v1/listen         open connection: "namespace 17 has something new"
POST /v1/namespaces/{id}/members               DELETE …/members/{user}
```

**3. Data model** — everything is partitioned by `namespace_id`. A **namespace** is a folder tree with its own history: one per user, and one per shared folder.

| Table | Key | Content |
|---|---|---|
| `files` | namespace, file_id | parent folder, name (unique in its folder), current rev, deleted? |
| `revisions` | namespace, file_id, rev | size, block hashes, author, time |
| `journal` | namespace, seq | what changed: file_id, rev, or "moved" / "deleted" |
| `members` | namespace, user | role, place in the user's tree |
| `blocks` | hash | location, size, last seen |

**4. High-level design**

```mermaid
flowchart TD
    A["Laptop A<br/>finds a change, cuts blocks"] -->|"1. commit, 4. again"| M["Metadata service"]
    M -->|"2. missing blocks"| A
    A -->|"3. upload"| B["Block service"]
    B --> O[("Object storage<br/>blocks by hash")]
    M -->|"new rev + journal entry"| D[("Metadata store<br/>by namespace")]
    M -->|"5. event"| Q["Queue"]
    Q --> N["Connection servers<br/>94"]
    N -->|"6. something new"| L["Laptop B"]
    L -->|"7. changes after 8123"| M
    L -->|"8. load blocks"| B
    D -->|"blocks in use"| G["Clean-up job"]
    G -->|"delete the rest"| O
```

*Reading the diagram:* the numbers follow one change. The message in step 6 is only a hint. If it gets lost, laptop B finds the change with its next question, because the journal is the truth.

*Time budget for the 5 seconds* (1 MB): noticing and hashing 1 s + upload 0.4 s + commit and hint 0.2 s + download 0.4 s = **2 s**, with room for a slow connection.

**5. Deep dives**

**5.1 Blocks and deduplication**

| Way to cut | One byte inserted at the front of a file | Cost |
|---|---|---|
| fixed size, 4 MB | every block shifts, all are new | trivial |
| **content-defined**: cut where a rolling hash of the last bytes has a certain pattern | one or two new blocks | more CPU, uneven sizes |
| send differences inside a block | a few KB | the old block must be at hand on both sides |

*Decision:* fixed 4 MB blocks with SHA-256, as Dropbox described in [2014](https://dropbox.tech/infrastructure/streaming-file-synchronization). Our average file (2 MB) is a single block anyway, and photos and videos hardly ever change. Small content-defined blocks of 64 KB would find more duplicates, but 350 PB would give 5.5 trillion blocks; at 100 bytes each, their index alone needs 550 TB instead of 25 TB. Switch to them for products such as backups, where large files change a little every day.

**Whose duplicates?** If the server answers "I have this block already" for *any* user's block, two attacks open up. A stranger can test whether a certain file exists. And whoever knows only the *hash* of a file can claim it and download the content ([Proofs of Ownership in Remote Storage Systems, 2011](https://eprint.iacr.org/2011/207)). *Decision:* `missing` leaves out only blocks that this namespace already has. Duplicates between strangers are uploaded and then merged silently on the server. That costs bandwidth but saves the storage.

**5.2 The sync protocol**

- **Commit** is one transaction in the namespace's partition: is the user a member? Are all blocks there? Is `base_rev` still current? Then take the next `seq`, write the revision and the journal entry. `op_id` makes a repeated request harmless.
- **Catching up:** each device remembers one number per namespace. "Everything after 8,123" is the same question after three seconds and after three weeks.
- **The client writes safely:** load the blocks into a temporary file, check the hash, then rename it. The user never sees half a file.
- **Deleted here, or new there?** `plan.docx` is in the cloud but not on the disk. Both explanations are possible. So the client stores a third tree: the state at the last successful sync. If the file was in it, the user deleted it here; if not, it is new in the cloud. Dropbox calls it the [Synced Tree (2020)](https://dropbox.tech/infrastructure/-testing-our-new-sync-engine).
- **Moves:** files have a stable `file_id`, so renaming a folder with 10,000 files is one entry. With "delete here, add there", an interruption in the middle looks like data loss. Dropbox's old engine had this weakness, one reason for a [rewrite (2020)](https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine).

**5.3 Conflicts**

Ben's commit says `base_rev = 7`, but the server is at 8: answer `409`.

| Reaction | Problem |
|---|---|
| the last writer wins | Ana's work disappears silently |
| lock files while editing | impossible offline; forgotten locks |
| merge | works for text only; the server can't merge a photo |
| **keep both** | the user must compare them |

*Decision:* keep both. Ben's client loads version 8 and saves his own file under a new name, "plan (Ben's conflicted copy)", as [Dropbox does](https://help.dropbox.com/organize/conflicted-copy). For "edited here, deleted there", the edit wins and the file comes back. The server rejects a move that would put a folder inside itself.

**5.4 Sharing**

A shared folder is **one** namespace that appears in the tree of each member. A change is committed once and announced to the members' devices. The alternative, a copy per member, multiplies writes and creates conflicts between copies.

*Permissions* are checked at every commit, change list and download. A download names a file and a revision, never only a hash. Signed URLs live for 1 minute, so a removed member is out in time. Files already on that person's laptop stay there; no service can guarantee otherwise.

**6. Failure modes**

| What breaks | Users see | We do |
|---|---|---|
| connection servers | changes arrive late | clients ask every 5 minutes, at random times; they reconnect spread over 10 minutes (25,000/s) |
| a laptop crashes while uploading | nothing | the next commit asks for the missing blocks; the rest is there |
| one metadata partition | some folders don't sync; local work continues | the replica takes over; clients repeat with the same `op_id` |
| the clean-up deletes a block in use | **a lost file** | mark blocks without a reference, wait 30 days, check again, then delete; a commit that uses a block removes the mark |
| ransomware or a buggy client | thousands of changed files | restore the folder to an earlier `seq`; stop a device that deletes unusually much |

**7. Trade-offs to mention:** 4 MB blocks (small index) against finer ones (less to send); no cross-user "I have it already" (more bandwidth, no leak); conflicted copies (work for the user, never a loss).
</details>

## Follow-up questions

<details><summary>1. The journal grows forever. What do you do, and what happens to a laptop that was off for a year?</summary>

Keep entries for, say, 90 days. A device with an older number gets "start again": it loads the complete current file list and compares it with its Synced Tree. That is slower but needs no upload of unchanged files, because their hashes match.
</details>

<details><summary>2. Somebody puts 10,000 files (20 GB) into a folder with 1,000 members. What happens?</summary>

The commit is easy: a few batches and one hint per device. The downloads are not: 1,000 × 20 GB = 20 TB; within one hour that is 44 Gbit/s, almost our whole normal peak. Show files as placeholders and load them when they are opened, let devices in one office copy from each other, and give small updates priority over bulk.
</details>

<details><summary>3. Two people edit the same document all day. Conflicted copies drive them mad. Now what?</summary>

File sync sees only complete files, so it can't do better. You need an editor that sends single edits: the next problem, [DP-04 — collaborative editor](DP-04_collaborative_editor_google_docs.md).
</details>

<details><summary>4. A company wants to hold the encryption keys itself. What do you lose?</summary>

Deduplication with other customers, because the same file gives different encrypted blocks. If the key exists only on the devices, you also lose web preview, search and password recovery. Within the company, duplicates still work if its devices share a key.
</details>

## More practice

- [Streaming File Synchronization (Dropbox, 2014)](https://dropbox.tech/infrastructure/streaming-file-synchronization) — block lists, journal and commit in a real system, and how to start downloading before the upload has ended.
- [Testing our new sync engine (Dropbox, 2020)](https://dropbox.tech/infrastructure/-testing-our-new-sync-engine) — the three trees, and how to test millions of odd situations.
- [FastCDC: content-defined chunking (USENIX ATC 2016)](https://www.usenix.org/conference/atc16/technical-sessions/presentation/xia) — how to cut files by content, fast.
