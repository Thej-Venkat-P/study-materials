# Consistency, CAP and consensus — what copies may disagree about, and how they agree

**10 · System design › Fundamentals · Lesson 08** · ~95 min · Level: Core · Prerequisites: [lesson 07 — Replication, partitioning and consistent hashing](07_replication_partitioning_consistent_hashing.md), [Transactions and concurrency](../../02-core-cs/01-databases/11_transactions_and_concurrency.md) · updated: 2026-12-26

> **Assignment:** [SD-08 · Gift cards in three regions](../03-assignments/SD-08_consistency_cap_and_consensus.md).

## What you'll learn

- Place **linearizable, sequential, causal, session** and **eventual** consistency on a scale, with an anomaly for each.
- State **CAP** correctly, correct five common myths, and use **PACELC** for the days without a failure.
- Say what **R + W > N** guarantees, and four things that it doesn't.
- Elect a leader safely, with **leases and fencing tokens**.
- Explain **Raft** in two minutes.
- Choose between **two-phase commit** and a **saga**.
- Order events without trusting clocks: **Lamport** and **vector clocks**.

## Big picture

Three friends keep the same shopping list, each on their own sheet, and tell each other about changes by text message. As long as all messages arrive at once, there seems to be *one* list. But messages are late, phones are off, and two people cross out "milk" at the same moment. Now you need rules. May I act on my own sheet, or must I first ask the others? What if they don't answer?

Every replicated system faces these questions. The honest answer costs either **waiting** (ask the others first) or **surprises** (act now, repair later). This lesson gives the choices names, so that you can choose per operation.

**Running example.** *Nook* is a booking site for small hotels. Its data is copied to three data centres.

| Operation | What must never happen |
|---|---|
| Book the last free room | two guests get the same room |
| "My bookings" | I booked, and my booking isn't there |
| Reviews and the owner's replies | a reply is visible, but the review isn't |
| "312 people looked at this hotel" | nothing serious |
| Nightly job that charges no-shows | a guest is charged twice |

## 1. Consistency models: a scale of promises

A **consistency model** is a promise about which values a read may return. Here is the scale from strong to weak:

| Model | The promise in plain words | Nook example that needs it |
|---|---|---|
| **Linearizable** | There seems to be one copy. Each operation takes effect at one moment between its start and its end. So once a write is finished, *everyone* sees it. | the last room |
| **Sequential** | Everyone sees all operations in the same order, and each client's own operations in the order it made them. But that order may lag behind real time. | a feed of room changes that all workers process in the same order |
| **Causal** | If B could have been caused by A, nobody sees B without A. Unrelated operations may appear in different orders. | review and reply |
| **Session guarantees** | Promises to *one* user only: I see my own writes, and I never go back in time ([lesson 07](07_replication_partitioning_consistent_hashing.md)). | "my bookings" |
| **Eventual** | If writes stop, all copies become equal some day. Nothing is said about before that. | view counter |

What does a *missing* guarantee look like? The room is free, then Ana books it:

```mermaid
sequenceDiagram
    participant A as Ana
    participant N1 as Copy in Dublin
    participant N2 as Copy in Paris
    participant B as Ben
    A->>N1: book room 12
    N1-->>A: booked
    A->>B: phone call, "I got the last room!"
    B->>N2: is room 12 free?
    N2-->>B: yes, free
    N1-)N2: room 12 is taken (arrives late)
```

**What just happened:** Ben's read *started after* Ana's write had *finished*, and still returned the old value. That breaks linearizability. It does **not** break eventual consistency (the copies become equal later). It doesn't break causal consistency either, because the system never saw the phone call. Users have such side channels all the time. This is why "eventually consistent" feels broken to them.

**Don't mix it up with "serializable".** They come from two different worlds, and interviewers like to ask:

| | **Linearizable** | **Serializable** |
|---|---|---|
| About | single operations on one object | *transactions* on many objects |
| Promise | respects real time | the result equals *some* one-after-the-other order |
| Doesn't promise | anything about groups of operations | that the order matches real time |

Both together are called **strict serializable**: transactions that behave as if they ran one by one, in real-time order. Etcd and Spanner promise this. ([Jepsen's map](https://jepsen.io/consistency/models) shows all models and which one implies which.)

**The price list.** During a network failure, linearizable and sequential systems can't answer on every node. Causal consistency and read-your-writes can, if each client stays with its server. Eventual consistency always can. That brings us to CAP.

## 2. CAP, without the myths

Suppose the network between the data centres breaks: Paris can't reach Dublin and Frankfurt. This is a **partition**. (Unlucky wording: it has nothing to do with the data partitions of [lesson 07](07_replication_partitioning_consistent_hashing.md).) A guest in Paris wants to book room 12.

```mermaid
flowchart LR
    subgraph MIN["Cut off: 1 of 3"]
        P["Paris"]
    end
    subgraph MAJ["Majority: 2 of 3"]
        D["Dublin"]
        F["Frankfurt"]
        D --- F
    end
    P -. "no messages get through" .- D
    G["Guest in Paris"] -->|"book room 12"| P
    P --> C1["Refuse: stays consistent"]
    P --> C2["Accept: stays available,<br/>perhaps a double booking"]
```

There is no third option. If Paris accepts the booking, it can't know whether Dublin has just sold the same room. That is the whole theorem. In the precise form that [Gilbert and Lynch](https://www.comp.nus.edu.sg/~gilbert/pubs/BrewersConjecture-SigAct.pdf) proved in 2002: in a network that can lose messages, no system can guarantee both

- **C**onsistency: *linearizability* of a read/write object, and
- **A**vailability: *every* request to a node that hasn't failed gets a (non-error) answer.

**P**artition tolerance means that the guarantee must hold even while messages are lost.

| Myth | Correction |
|---|---|
| "Pick two of three." | You don't pick partitions, they happen. The choice is C or A *during* a partition. Without one you can have both. |
| "A CP system is down during a partition." | Only the minority side refuses. Dublin and Frankfurt keep working, and clients who reach them notice nothing. |
| "A means high uptime." | CAP's A means that *every* working node must answer, however long it takes. A system without it can still have excellent uptime. |
| "The C is the C of ACID." | ACID's C means "the rules of the data hold". CAP's C is linearizability. |
| "Database X is AP." | It depends on the operation and the settings. And many common set-ups are **neither**: with one leader and asynchronous followers, reads can be stale (no C), and clients cut off from the leader can't write (no A). |

So the useful sentence isn't "Nook is CP". It is: "*Booking* refuses when it can't reach a majority. *Showing the hotel page* always answers, perhaps with old data."

**PACELC: the choice on ordinary days.** Partitions are rare. Distance is always there. Daniel Abadi's extension says: if there is a **P**artition, choose **A** or **C**; **E**lse, choose **L**atency or **C**onsistency. A linearizable write must hear from other copies before it answers:

| Copies are in | Waiting per write | Without waiting |
|---|---|---|
| three zones of one region | about 0.5–1 ms | about 0 |
| three continents | about **150 ms** | about 0 |

In one region, strong consistency is nearly free. Across oceans it costs more than everything else in the request. Abadi's [2012 article](https://www.cs.umd.edu/~abadi/papers/abadi-pacelc.pdf) classified the default settings of that time: Dynamo, Cassandra and Riak as PA/EL, HBase and VoltDB as PC/EC. Today many products let you choose. DynamoDB global tables, for example, offer an asynchronous mode and a strongly consistent mode that uses exactly three regions ([docs](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/V2globaltables_HowItWorks.html), as of December 2026).

## 3. Quorums: useful, and weaker than they look

Leaderless stores send each write to all N copies and wait for **W** confirmations. A read asks **R** copies and takes the newest version. If

```text
R + W > N
```

then every group of R copies shares at least one member with every group of W copies. So a read that starts after a write has finished meets at least one copy with that write.

| N = 3 | Copies that may be down for writes / reads | Overlap? |
|---|---|---|
| W = 2, R = 2 | 1 / 1 | yes, the usual choice |
| W = 3, R = 1 | 0 / 2 | yes, but one dead node stops all writes |
| W = 1, R = 1 | 2 / 2 | no: fast, may be stale |

If each node is up 99 % of the time, independently, then two of three are up 99.97 % of the time, and *all* three only 97.0 %. That is why W = N is rarely a good idea.

**What the formula does not give you:**

1. **Not linearizable during a write.** A write to room 12 has reached copy 1, but not yet 2 and 3. Ana reads copies 1 and 2: "taken". A moment later Ben reads copies 2 and 3: "free". New, then old. To prevent this, a reader must write the newest value back to a majority *before* it answers.
2. **A failed write isn't undone.** One copy confirmed, two timed out. The client gets an error, but the value may still appear later.
3. **"Newest" needs a judge.** With timestamps, a server whose clock runs 100 ms ahead wins against a write that came after it. That write is lost silently. (Section 7 has better judges.)
4. **Sloppy quorums** (Dynamo's name) accept writes on *other* nodes when the right ones are down. More available, but the overlap is gone until the data is handed back.

And the most important one for Nook: **a quorum can't do "check, then act".** Two guests both read "free" from a majority, and both write "mine" to a majority. All rules were followed, and the room is sold twice. "Only if it's still free" (*compare-and-set*) needs one agreed order of the two requests. That takes a leader or consensus.

## 4. One leader, really only one

The simplest way to get one order is one decision-maker. The hard part is making sure that there are never two.

The usual tool is a **lease**: a lock that expires. The leader holds it for, say, 10 seconds and renews it all the time. If the leader dies, the lease runs out, and another node takes over. Now the famous problem: a computer can *freeze*. A long garbage collection, a paused virtual machine, or an overloaded disk stops a program for 15 seconds, and the program doesn't notice.

```mermaid
sequenceDiagram
    participant A as Worker A
    participant L as Lock service
    participant B as Worker B
    participant S as Storage
    A->>L: get the lease
    L-->>A: yes, token 33
    Note over A: frozen for 15 seconds
    Note over L: lease of A has expired
    B->>L: get the lease
    L-->>B: yes, token 34
    B->>S: charge guests, token 34
    S-->>B: ok, highest token is now 34
    Note over A: wakes up, still thinks it is the leader
    A->>S: charge guests, token 33
    S-->>A: rejected, 33 is older than 34
```

**What just happened:** checking the lease before writing doesn't help A, because it may freeze right *after* the check. The cure is the **fencing token**: a number that grows each time the lease is given out. The *storage* remembers the highest number and rejects smaller ones. So a sleeping ex-leader can do no harm once the new one has written. (Fencing doesn't undo what the old leader wrote before; the new one must read the current state first.)

Rules for your design:

- The protected resource must check the token. If it can't (an e-mail provider, a payment API), use an **idempotency key**, so that the second attempt has no effect.
- The token must come from a service that gives numbers in order: the revision in etcd, or the transaction id in ZooKeeper.
- Ask what the lock is *for*. If a double run only wastes work, a simple lock in Redis is enough. If a double run does damage, you need tokens ([Kleppmann's article](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) makes this distinction).

## 5. Consensus: the idea behind Raft

But who runs the lock service? If it is one machine, it is a single point of failure. If it is several, they must agree. **Consensus** means: several nodes agree on the same value, and never change their mind, although some may crash and messages may get lost.

The key trick is the **majority**. Two majorities of the same group always share a member. So two different decisions can't both get one, and that member remembers what was decided.

[Raft](https://raft.github.io/) builds a *replicated log* from this: the same commands in the same order on every node. Three parts:

**1. Elect a leader.** Time is divided into **terms**, numbered 1, 2, 3 … Followers expect regular heartbeats from the leader. If they stop, a follower waits for a random time (the paper suggests 150–300 ms, so that not all start at once), increases the term, and asks for votes. Each node votes once per term. A majority makes the leader, so there is **at most one leader per term**.

```mermaid
flowchart LR
    F(["Follower"]) -->|"no heartbeat:<br/>new term, ask for votes"| C(["Candidate"])
    C -->|"votes from<br/>a majority"| L(["Leader"])
    C -->|"another leader<br/>appeared"| F
    L -->|"saw a higher term"| F
```

If two candidates split the votes, nobody wins, and after another random wait a new term begins.

**2. Copy the log.** Clients send commands to the leader. It appends the command to its log and sends it to the followers. When a **majority** has stored it, the entry is **committed**: it will survive. The leader answers the client. (Precisely: a leader counts copies only for entries of its *own* term. Older entries are committed together with the next new one.)

**3. Never lose a committed entry.** A node votes only for a candidate whose log is at least as up to date as its own. Every committed entry is on a majority, and every winner needs votes from a majority. So at least one voter has the entry, and it refuses candidates without it.

Now the partition of section 2 is easy. If the old leader sits alone in Paris, it can still accept commands, but it can't commit them: it never reaches a majority. Dublin and Frankfurt elect a new leader with a higher term. When Paris returns, it sees the higher term, steps down, and throws its uncommitted entries away. The term works like a fencing token. (One ordered log, used to its limit: the [stock exchange](../02-case-studies/20_stock_exchange.md) replays it to get the same state again, event by event.)

| Nodes | Majority | Failures survived |
|---|---|---|
| 3 | 2 | 1 |
| 4 | 3 | 1 (no better than 3) |
| 5 | 3 | 2 |

**What it costs, and where to use it.** Each decision needs a round trip to a majority and a disk write there. All writes go through one leader. So nobody puts terabytes through a single group. Two patterns:

- **A small, strongly consistent core** (etcd, ZooKeeper) for facts like "who leads partition 7", next to a big, simpler data store.
- **One group per data partition**, thousands of them, as in CockroachDB or (with Paxos) Spanner.

Three fine points that make you sound like you have used it. *Reads* also need care: a leader that was replaced without noticing would serve old data, so it confirms its role with a majority first, or relies on a time-based lease. *Safety* holds always, but *progress* needs reasonable timing: a famous result (FLP, 1985) shows that no deterministic algorithm can guarantee to finish in a fully asynchronous network if even one node may crash. And Raft handles crashed nodes, not lying ones. Use an existing implementation; don't write your own.

## 6. One action, several systems: 2PC or a saga

A booking touches three places: Nook's rooms, the payment provider, and the loyalty points in another database. All of it should happen, or nothing.

**Two-phase commit (2PC).** A coordinator asks everyone "can you commit?". Each participant that says yes *must* be able to do it later, so it keeps its locks. Then the coordinator says "commit" to all. (The databases lesson on [replication and sharding](../../02-core-cs/01-databases/15_replication_sharding_and_scaling.md) shows the messages.) If the coordinator dies between the two phases, the participants are stuck: they may neither commit nor give up.

**A saga.** A chain of ordinary local transactions. If step 3 fails, *compensating* steps undo the earlier ones: release the room, refund the money.

```mermaid
flowchart LR
    S1["1. Hold the room<br/>for 10 minutes"] --> S2["2. Charge the card"]
    S2 --> S3["3. Confirm the room,<br/>add points"]
    S2 -->|"card refused"| C1["Release the room"]
    S3 -->|"fails for good"| C2["Refund the card"]
    C2 --> C1
```

| | **2PC** | **Saga** |
|---|---|---|
| Others see half-finished work? | no, if the databases isolate it | **yes**: "room held", "refund pending" |
| When something is down | participants block, locks stay | the chain waits or runs backwards |
| Works with outside services | only if they speak the protocol; payment providers don't | yes |
| Your work | little; the database does it | states, compensations, idempotent steps |
| Use it for | partitions *inside one database product* | steps across services and companies |

2PC isn't consensus. 2PC needs a yes from **all**; consensus needs a **majority**. They combine well: Spanner runs 2PC between groups, and each group (the coordinator's too) is replicated with Paxos. So no single crash blocks a transaction.

For Nook it must be a saga, because the payment provider will never hold locks for us. Look at how step 1 is designed: "hold for 10 minutes" makes the half-finished state a normal, visible state that ends by itself. How to build and steer sagas is part of [lesson 18](18_microservices_and_architecture_patterns.md) — microservices and architecture patterns.

## 7. What happened first? Clocks you can trust

Two hotel employees edit the same description, one in Dublin, one in Paris. Which edit is newer? The clocks of two servers differ by milliseconds, sometimes by far more, and they can jump backwards. So a timestamp doesn't prove an order. ([Lesson 19](19_unique_ids_and_clocks.md), section 8, shows how clocks jump, and what this does to IDs.)

Leslie Lamport's idea (1978): forget the time, look at **cause**. Event *a* **happened before** event *b* if they are on the same node in that order, or if *a* sent a message that *b* received, or through a chain of such steps. If neither happened before the other, they are **concurrent**: neither can have influenced the other.

**Lamport clock.** Each node keeps one counter. Add 1 for each event; send the counter with each message; on receiving, take max(own, received) + 1.

**Vector clock.** Each node keeps one counter *per node*. On receiving, take the maximum of each entry, then add 1 to your own.

An example with three nodes. A sends a message to B (a2 → b2), later B sends one to C (b3 → c2):

| Event | What happens | Lamport | Vector (A, B, C) |
|---|---|---|---|
| a1 | local edit on A | 1 | (1, 0, 0) |
| a2 | A sends to B | 2 | (2, 0, 0) |
| b1 | local edit on B | 1 | (0, 1, 0) |
| b2 | B receives from A | 3 | (2, 2, 0) |
| b3 | B sends to C | 4 | (2, 3, 0) |
| c1 | local edit on C | 1 | (0, 0, 1) |
| c2 | C receives from B | 5 | (2, 3, 2) |

Compare c1 with b3. The Lamport numbers say 1 < 4, but that proves nothing: C hadn't heard from anybody. The vectors (0, 0, 1) and (2, 3, 0) show it: each is larger in some place, so the events are **concurrent**. That is a real conflict, and somebody must merge.

| | Lamport clock | Vector clock |
|---|---|---|
| a happened before b → | L(a) < L(b) | V(a) < V(b) |
| The other direction | **not** true | true |
| Finds conflicts | no | **yes** |
| Size | one number | one number per writer |
| Use | a total order that respects cause (break ties by node name) | detecting concurrent updates, as in the Dynamo paper |

**What just happened:** with a vector clock, the store no longer guesses with timestamps which edit "wins". It knows whether one edit *replaced* the other or whether both are news. In the second case it keeps both and lets the application merge.

Two modern relatives, by name: **hybrid logical clocks** combine a normal timestamp with a Lamport counter (CockroachDB uses them). Spanner's **TrueTime** gives a time *interval* that is guaranteed to contain the true time (a few milliseconds wide in the 2012 paper), and each commit waits until the interval has passed.

## Visualize it

How to decide, for one operation at a time:

```mermaid
flowchart TD
    Q1{"Would a stale read or a lost<br/>update do real damage?"} -->|"no"| E["Eventual<br/>+ session guarantees"]
    Q1 -->|"yes"| Q2{"Is it check, then act,<br/>on ONE record?"}
    Q2 -->|"yes"| L["Leader or consensus group,<br/>conditional write"]
    Q2 -->|"no"| Q3{"Several records:<br/>all in one database?"}
    Q3 -->|"yes"| T["Transaction, best<br/>inside one partition"]
    Q3 -->|"no"| S["Saga with<br/>idempotent steps"]
    L --> R["Protect side effects with<br/>a fencing token"]
```

Applied to Nook:

| Operation | Choice | During the partition, in Paris |
|---|---|---|
| Book the last room | conditional write through the leader of that hotel's partition | refuse, or accept as "request, we'll confirm" |
| My bookings | read-your-writes | show the local copy |
| Reviews and replies | causal: keep both in one partition | show the local copy |
| View counter | eventual | keep counting locally, add up later |
| Nightly charges | lease + fencing token + idempotency key per booking | don't start |

*Reading it:* only two of five operations pay for strong consistency. The answer "request, we'll confirm" shows that the best way out of CAP is often a better *product* decision.

## Common mistakes

- **Calling a whole system "CP" or "AP".** → Name the operation and what it does during a partition.
- **"R + W > N, so it's strongly consistent."** → It gives overlap. It gives neither compare-and-set nor linearizable reads during a write.
- **Last write wins, by server clock.** Updates vanish without an error → use versions, conditional writes or vector clocks.
- **A lock with a timeout, and nothing else.** A frozen holder wakes up and writes → fencing token or idempotent action.
- **An even number of consensus nodes, or two data centres.** With two sites, no majority survives the loss of the larger one → three sites, or a small tie-breaker in a third.
- **Strong consistency for everything, across continents.** Each write pays 150 ms → keep the copies that must agree close together.
- **Eventual consistency without asking what users will see.** → Add session guarantees; they are cheap.
- **A saga without idempotent steps.** Retries charge twice → give each step a key.

## Interview corner

**Q1. Explain the CAP theorem. What do people get wrong?**

<details><summary>Answer</summary>

When messages between nodes are lost, a replicated system can't both stay linearizable and answer every request on every working node. During a partition, a node without contact to the others must either refuse or risk a wrong answer. Common errors: "pick two of three" (partitions aren't optional), treating it as a label for a product (it is per operation and setting), confusing its C with ACID's, and forgetting normal days, where the trade-off is latency against consistency (PACELC).
</details>

**Q2. What is the difference between linearizable and serializable?**

<details><summary>Answer</summary>

Linearizable is about single operations on one object and real time: once a write has finished, all later reads see it. Serializable is about transactions on many objects: the result equals some serial order, which may differ from real time. A serializable database may let me read an old snapshot; a linearizable register gives no protection for two objects together. Strict serializable means both.
</details>

**Q3. Is a store with N = 3, W = 2, R = 2 strongly consistent?**

<details><summary>Answer</summary>

Not automatically. A read that starts after a finished write meets at least one copy with it. But during a write, one reader can see the new value and a later one the old value, unless readers repair a majority before answering. Failed writes may appear later, clock-based conflict resolution can drop updates, and sloppy quorums remove the overlap. It also can't do compare-and-set. For that I use a leader or consensus.
</details>

**Q4. How does Raft make sure that two leaders don't both commit?**

<details><summary>Answer</summary>

A leader commits an entry of its own term only when a majority has stored it, and each node votes once per term. Two leaders can exist for a moment, but in different terms. The nodes that elected the newer one know its higher term and reject the old one's messages, so the old leader can't reach a majority any more. When it hears the higher term, it steps down. The up-to-date rule for votes makes sure that the new leader already has every committed entry.
</details>

**Q5. When do you prefer a saga to two-phase commit?**

<details><summary>Answer</summary>

When the steps belong to different services or companies, take long, or must go on while one of them is down. 2PC gives atomicity and hides intermediate states, but participants hold locks and block if the coordinator is lost, and outside services don't support it. A saga is available but shows intermediate states, so I design them on purpose (held, pending, confirmed), and make steps and compensations idempotent.
</details>

## Exercises

### Exercise 1 — name the weakest model that is enough (easy)

(a) A counter of likes. (b) After changing my password, the old one must not work anywhere. (c) In a chat, an answer never appears before its question. (d) After I edit my profile, *I* see the new version.

<details><summary>Solution</summary>

- (a) **Eventual.**
- (b) **Linearizable** for the password check: "anywhere, from now on" is a real-time promise to everyone.
- (c) **Causal.** Keeping a chat in one partition gives you that and more.
- (d) **Read-your-writes**, a session guarantee. Others may see the old profile for a while.
</details>

### Exercise 2 — compare the vectors (medium)

Three replicas A, B, C store versions of one document, with these vector clocks: v1 = (2, 1, 0), v2 = (2, 2, 0), v3 = (3, 1, 0), v4 = (3, 2, 1). Which pairs are ordered, which are in conflict? Which versions may the store throw away?

<details><summary>Solution</summary>

- v1 < v2, v1 < v3, v1 < v4: v1 is the ancestor of all.
- v2 and v3: 2 < 3 in the first place, 2 > 1 in the second. **Concurrent**, a conflict.
- v2 < v4 and v3 < v4: each entry of v4 is at least as large.

So v4 was written by somebody who had seen both v2 and v3: it is the merge. The store may drop v1, v2 and v3. Without v4 it would have to keep v2 *and* v3.
</details>

### Exercise 3 — two data centres (medium)

Your company has two data centres and wants a consensus cluster that "survives the loss of either one". A colleague suggests 3 nodes in the first and 2 in the second. Does it work? What do you propose?

<details><summary>Solution</summary>

It doesn't. The majority of 5 is 3. If the second centre fails, the 3 nodes continue. If the *first* fails, only 2 remain: no majority, no writes. Moving nodes around doesn't help, because one centre always holds at least half. And letting the 2 continue alone would be dangerous: if only the *link* is broken, both sides would decide.

Proposal: a third location with one small node, for example in a public cloud region: 2 + 2 + 1. Any single location may fail, and 3 of 5 remain. If that is impossible, accept a manual switch: a person makes sure that the first centre is really off before the second takes over.
</details>

### Exercise 4 — the double refund (hard)

A refund service runs on 4 machines. A worker takes a job from a table, calls the payment provider, then marks the job as done. Sometimes a refund is paid twice. Give two different sequences of events that cause this, and a design that prevents both. The provider accepts an idempotency key.

<details><summary>Solution</summary>

**How it happens**
1. Worker 1 calls the provider, the refund is paid, and the worker crashes *before* it marks the job. Worker 2 finds the open job and pays again.
2. Worker 1 takes the job with a 30-second lock and freezes. The lock expires, worker 2 pays and marks the job. Worker 1 wakes up and pays too.

**Design**
- Take the job with a conditional write: `UPDATE jobs SET owner = :me, lease_until = …, token = token + 1 WHERE id = :id AND state = 'open' AND lease_until < now()`. This reduces double work, but can't prevent case 1 or 2 alone.
- Send the **job id as the idempotency key** to the provider. The second call returns the first result, and no money moves. This closes both cases.
- Mark as done only if the token is still yours (`WHERE token = :my_token`), so that a late worker can't overwrite a newer state.
- Each day, compare your refunds with the provider's list. Idempotency keys expire after some time, and bugs happen.

Notice what *didn't* help: a better lock. "Exactly once" between two systems comes from **at least once + idempotent**, not from locking.
</details>

## Recap

- Consistency is a scale of promises. Choose the weakest one that the operation can live with.
- CAP: while messages are lost, a cut-off node must refuse or risk a wrong answer. On all other days, you trade latency for consistency (PACELC).
- R + W > N gives overlap, not linearizability, and never compare-and-set.
- A lease alone is unsafe. Fencing tokens or idempotent actions make a late ex-leader harmless.
- Raft: majorities, terms, a replicated log. 2f + 1 nodes survive f failures.
- 2PC inside one database product; sagas across services.
- Lamport clocks give an order that respects cause; vector clocks also find conflicts.

## Go deeper

- [Jepsen — Consistency models](https://jepsen.io/consistency/models) — a clickable map with a short, precise page per model.
- [Please stop calling databases CP or AP](https://martin.kleppmann.com/2015/05/11/please-stop-calling-databases-cp-or-ap.html) — why the labels fail, with examples.
- [Eric Brewer — CAP twelve years later](https://www.infoq.com/articles/cap-twelve-years-later-how-the-rules-have-changed/) — the author of CAP corrects "two of three".
- [The Raft site](https://raft.github.io/) — the paper, a playable simulation, and a list of implementations; [The Secret Lives of Data](https://thesecretlivesofdata.com/raft/) is a gentler animation.
- [How to do distributed locking](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) — leases, freezes and fencing tokens.
- [Time, Clocks, and the Ordering of Events in a Distributed System](https://lamport.azurewebsites.net/pubs/time-clocks.pdf) — Lamport's 1978 paper, short and readable.
- [Spanner: Google's Globally-Distributed Database](https://research.google/pubs/spanner-googles-globally-distributed-database-2/) — Paxos groups, 2PC and TrueTime in one system.

**Next:** [lesson 09 — Message queues and streaming](09_message_queues_and_streaming.md).
