# Chat and messaging — forty million open connections and no lost message

**10 · System design › Case studies · Lesson 05** · ~90 min · Level: Core · Prerequisites: [APIs and WebSockets](../../02-core-cs/03-networking/07_apis_rest_grpc_graphql_websockets.md), [load balancing](../01-fundamentals/03_load_balancing_and_proxies.md), [message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md) · updated: 2026-12-26

## What you'll learn

- Keep tens of millions of connections open, and find the server that holds the connection of a given user.
- Follow a message from one phone to another, online and offline, without losing or duplicating it.
- Give messages an order that all devices agree on, and use it to detect gaps.
- Synchronise several devices with one numbered list of updates per user.
- Build "delivered", "read", "typing" and "online" without drowning in small events.
- Explain what end-to-end encryption changes in the design.

## Big picture

On an ordinary website the client asks and the server answers. In a chat the server must speak **first**: when Ana writes, Ben's phone has to show the message although Ben asked for nothing.

Think of a post office that keeps a telephone line open to every customer. When a letter arrives, somebody must know *which of the 250 clerks* holds Ben's line. If Ben has hung up, the letter goes into his box, and he collects everything when he calls again.

Try the problem yourself for 45 minutes first: 100 million daily users, 4 billion messages a day, one-to-one chats and groups of up to 500 people, several devices per user.

What makes this system special: the connection servers are **stateful**. You can't send a request to "any server", because only one of them holds Ben's connection. And the promise is strict. A feed may lose a post without anybody noticing; a chat that loses one message has lost the user's trust.

## 1. Requirements

**Functional**

1. One-to-one and group messages (up to 500 members): text and media.
2. Delivery to all of a user's devices. Offline devices receive everything later.
3. Receipts: sent, delivered, read. Presence: online, last seen, typing.
4. The history is stored and can be read on a new device.

**Non-functional**

| Quality | Target |
|---|---|
| Latency | p99 below 500 ms from sender to receiver, both online, same region |
| Durability | once the sender sees "sent", the message can't be lost |
| Order | all members of a chat see the messages in the same order |
| Availability | 99.95 %; receipts and presence may fail before messages do |

**Out of scope:** voice and video calls ([case 16](16_live_video_zoom_and_twitch.md)), public channels with 100,000 readers (exercise 4), search, spam detection.

**Questions you would ask**

- *How large can a group be?* It decides how a message is distributed.
- *Does the server keep the history, or only the devices?*
- *Is end-to-end encryption required?* It removes the server's view of the content (section 6.6). We assume no, and then show what a yes would change.

## 2. Estimates

Assumptions: 100 million daily users, 40 messages sent per user and day, 40 % of the users connected at the busiest moment, on average 3 receivers per message, 300 bytes per stored message. One day ≈ 10⁵ s, peak = 3 × average.

| Quantity | Calculation | Result |
|---|---|---|
| Messages | 100 M × 40 = 4 billion/day | 40,000/s, **120,000/s at peak** |
| Deliveries | 120,000 × 3 receivers | 360,000/s at peak |
| Open connections | 100 M × 40 % | **40 million** |
| Connection servers | 40 M ÷ 200,000 per server = 200, plus 25 % reserve | **250** |
| Message storage | 4 billion × 300 bytes | 1.2 TB/day, 438 TB/year, **1.3 PB/year** with 3 copies |
| Heartbeats | 40 M ÷ 30 s | 1.3 million/s, 6,700 per server |

Is 200,000 connections per server realistic? WhatsApp reported more than [2 million on one machine](https://blog.whatsapp.com/1-million-is-so-2011) in 2012. We stay far below on purpose: when a server dies, all its clients reconnect at once, and 200,000 are easier to absorb than 2 million.

**What the numbers decide:**

- A connection server delivers only about 1,800 messages per second (360,000 ÷ 200). **Memory and connections** size this layer, not computing.
- 120,000 writes per second and 1.3 PB per year need a partitioned store that is good at writing.
- Presence can become larger than the messages themselves; section 6.5 does the calculation.

## 3. API

Messages travel over a **WebSocket**, a connection on which both sides may send at any time. Everything that isn't live uses normal HTTP.

```text
client → server   send       { client_msg_id, conversation_id, text or media_id }
server → client   ack        { client_msg_id, seq, server_time }           "sent"
server → client   update     { update_seq, type, conversation_id, seq, sender, text }
client → server   delivered  { update_seq }
client → server   read       { conversation_id, seq }
client → server   sync       { last_update_seq }                            after a reconnect
server → client   typing, presence                                          never stored

GET  /v1/conversations/{id}/messages?before_seq=...&limit=50                history
POST /v1/media                                                              → upload URL
```

Three numbers with different jobs, which are easily mixed up:

| Number | Chosen by | Counts | Answers |
|---|---|---|---|
| `client_msg_id` | the sending device, a random UUID | – | "have I stored this one already?" |
| `seq` | the server | messages of **one conversation**: 1, 2, 3, … | "in which order, and is one missing?" |
| `update_seq` | the server | everything that happened for **one user** | "what did this device miss?" |

**Why WebSocket?** Long polling (the client asks, the server waits with the answer) needs a new request after every message. Server-sent events only go in one direction. Both are useful as a fallback in networks that block WebSockets.

## 4. Data model

| Data | Partition key → sort key | Content |
|---|---|---|
| `messages` | (`conversation_id`, `bucket`) → `seq` | sender, type, text or media ID, time, `client_msg_id`, state |
| `members` | `conversation_id` → `user_id` | role, `delivered_seq`, `read_seq` |
| `user_updates` | `user_id` → `update_seq` | type, `conversation_id`, `seq`; kept for 30 days |
| `sessions` (memory only) | `user_id` → `device_id` | which connection server holds the device |

**The `messages` key follows the main question:** "the newest 50 messages of this chat". All of them lie side by side in one partition, already sorted. The `bucket` prevents a partition from growing without limit: we start a new one every 10,000 messages (`bucket = seq ÷ 10,000`, rounded down), so it stays near 3 MB. Discord also partitions by channel and bucket, but its bucket is a [time window](https://discord.com/blog/how-discord-stores-trillions-of-messages).

**Which store?** Writes dominate, there are no joins, every access uses one key: a wide-column store with an LSM engine, the design of [case study 03](03_distributed_key_value_store_and_cache.md). A sharded relational database works too. It gives easier transactions and needs more machines at this write rate.

**The unread badge needs no counter:** it is the newest `seq` of the chat minus my `read_seq`. (Deleted messages and your own ones make it slightly wrong; most products accept that or correct it on the device.)

## 5. High-level design

```mermaid
flowchart TD
    P["Phones, laptops"] -->|"WebSocket"| LB["Load balancer"]
    LB --> GW["Connection servers<br/>250, stateful"]
    GW --> CS["Chat service"]
    CS --> M[("Messages")]
    CS --> Q["Event log"]
    Q --> D["Delivery workers"]
    D --> U[("User updates")]
    D -->|"where is Ben?"| S[("Sessions<br/>in memory")]
    D -->|"online"| GW
    D -->|"offline"| N["Push notification service"]
```

**Connection servers** do as little as possible: check the login token, hold the connection, answer heartbeats, pass messages on. They contain no chat logic, so they rarely need a new version. That matters, because every restart cuts 200,000 connections.

**The chat service** contains the logic and has no state. **The delivery workers** find the receivers and their devices.

```mermaid
sequenceDiagram
    participant A as Ana's phone
    participant G1 as Connection server 17
    participant C as Chat service
    participant W as Delivery worker
    participant G2 as Connection server 203
    participant B as Ben's phone
    A->>G1: send, client_msg_id x7
    G1->>C: forward
    C->>C: is Ana a member? is x7 new?
    C->>C: store as seq 58 on two of three copies
    C-->>A: ack x7, seq 58 (one tick)
    C-)W: event: message 58
    W->>W: append to the updates of Ben and Ana
    W->>G2: sessions says Ben is on 203
    G2->>B: update 8124: message 58
    B-->>G2: delivered 8124
    Note over A,B: the receipt returns to Ana the same way (two ticks)
```

The order of two steps carries the promise: **store first, confirm afterwards**. Before the `ack`, Ana's app shows a clock and repeats the message if necessary. After it, the server is responsible.

**If Ben is offline,** the update is stored in his list anyway. The worker finds no session and asks the notification service ([case study 06](06_notification_system.md)) to send a push. The push is only a wake-up call. The truth is in `user_updates`, and the app fetches it from there.

**Latency:** mobile network 50 ms, storing 5 ms, event log 10 ms, lookup and forwarding 2 ms, mobile network 50 ms: about 120 ms. That leaves a comfortable reserve below 500 ms.

## 6. Deep dives

### 6.1 Forty million connections

**Finding the right server.** Three ways to bring a message to Ben's connection:

| Way | How | Good for | Weak point |
|---|---|---|---|
| **Session table** | look up user → server, call that server | small chats | one lookup per receiver |
| **Topic per channel** | each connection server subscribes to the channels of its users | large channels: one message per *server* instead of per user | many subscriptions |
| **Fixed assignment** | a hash of the user ID decides the server | no lookup | a lost or new server moves users; load can't be balanced freely |

**Decision:** the session table, because our groups are small. Slack, with channels of thousands, uses the second way: *channel servers*, each responsible for a share of the channels by consistent hashing, send a message to all *gateway servers* that subscribed ([2023](https://slack.engineering/real-time-messaging/)).

**Keeping the table correct.** 40 million entries of 100 bytes are 4 GB: small. But when a connection server crashes, 200,000 entries are wrong. Therefore every *server* (not every connection) renews a lease every few seconds. If the lease ends, all its entries count as invalid. If a worker reaches the wrong server, that server answers "not here", and the worker treats Ben as offline. No message is lost, since it already is in his list.

**When a server dies,** 200,000 clients want to reconnect. If they all try in the same second, they overload the login. So clients wait a **random** time: spread over 60 seconds, it's 3,300 per second on 249 servers. After a failure of the whole region, all 40 million come back; spread over 10 minutes that is still 67,000 connections per second, each with a TLS handshake. Limit the rate on the server side too, and let the clients wait longer after every failed attempt ([lesson 12](../01-fundamentals/12_resilience_patterns.md)).

**Deployments** follow from this. A server stops accepting connections and closes the existing ones slowly over 10 minutes. With 10 servers at a time, a release takes about 4 hours. It is one more reason to keep this layer simple.

**Heartbeats** every 30 seconds show both sides that the connection lives, and stop routers from forgetting it. They end at the connection server and are never written to a database.

### 6.2 Order and duplicates

**Why not order by time?** Phones have wrong clocks, and servers differ by milliseconds. Two members could see "yes" and "no" in different orders, a real problem in a conversation.

**Decision: a counter per conversation.** For each conversation, one chat server at a time is responsible (consistent hashing over the conversation ID, [lesson 07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md)). It gives the next `seq`. During a failover two servers may believe that they are responsible, so the write itself must be safe: "insert `seq` 58 **only if it doesn't exist**". The loser takes 59.

The alternative is a time-ordered 64-bit ID (a [snowflake](../01-fundamentals/19_unique_ids_and_clocks.md)). It needs no coordination, and Discord uses it. It gives a stable order too, because everybody sorts by the same ID. But an ID says nothing about gaps: after 58 and 60 the client *knows* that 59 is missing, after two snowflakes it doesn't.

A global order over all conversations is not needed by anybody, and it would force all 120,000 messages per second through one counter.

**Duplicates.** The network can lose the `ack` after the message was stored. Ana's app then sends the message again. The chat service finds `client_msg_id` x7 in this conversation and answers with the old `seq` 58. On the way to Ben, the same thing can happen; his app ignores an `update_seq` that it already has. Together: every step **repeats until confirmed**, and every receiver **ignores what it knows**. The effect for the user is "exactly once", although the network can't provide it.

### 6.3 Several devices and offline time

Ben has a phone, a laptop and a tablet that lay in a drawer for two weeks. Each has missed something different.

**Naive:** ask every conversation "anything new since…?" With 300 conversations, that's 300 questions per reconnect.

**Decision: one numbered list of updates per user.** Everything that changes Ben's view is appended: a new message, a receipt, "read on another device", a new group name. Each device remembers the last number it has processed, and after a reconnect sends one question: "everything after 8,123". [Visualize it](#visualize-it) shows the sequence.

Facebook described this structure for Messenger in [2014](https://engineering.fb.com/2014/10/09/production-engineering/building-mobile-first-infrastructure-for-messenger/): a fully ordered queue of updates, with a pointer for each consumer. Moving from "pull everything again" to such small deltas saved about 40 % of the data besides media.

**The price:** fan-out on write, the same trade as in the [news feed](04_news_feed.md). With 3 receivers plus the sender's own devices, each message creates 4 entries: 480,000 small inserts per second at peak. An entry is a reference of about 50 bytes, not the text: 800 GB per day, 24 TB for 30 days, 72 TB with 3 copies. For groups of 500 that's acceptable. For channels with 100,000 members it is not; there the client asks per channel.

**The device from the drawer:** if its number is older than the list goes back (30 days), it gets a **snapshot**: the list of conversations with their latest messages, and then the list from now on. Older history is loaded when the user scrolls.

### 6.4 Receipts

"Read" for every single message would mean one database row per message *and* member. In a group of 500, one message would create up to 499 "delivered" and 499 "read" events, 998 small events for a single "ok".

**Decision: a high-water mark.** "Ben has read up to 58" covers all earlier messages. It is one number per member and conversation, which only grows. A late or repeated receipt with 55 changes nothing.

- The device reports at most once every few seconds, with the newest number.
- In a one-to-one chat the receipt is pushed to the sender immediately.
- In a group the sender's app loads the details ("read by 31") when the user opens them.

Receipts are the first thing to switch off under overload: messages have priority.

### 6.5 Presence and typing

Presence looks harmless. Assume every user comes and goes 10 times per day: 2 billion changes, 20,000 per second. If each change is sent to 50 contacts, that makes **1 million events per second on average, 3 million at peak**. That is eight times the message deliveries, for a green dot.

Reduce it in this order:

1. **Send it only to those who look.** The app subscribes to the people on the screen right now and unsubscribes when they scroll away. Slack made presence [subscription-only](https://docs.slack.dev/changelog/2018-01-presence-present-and-future/) for its clients in 2018.
2. **Don't believe short interruptions.** A phone in a lift disconnects for seconds. Show "offline" only after 60 seconds without a heartbeat.
3. **Keep it in memory.** "Last seen" is an entry with an expiry time. After a crash it fills itself again.

**Typing** is never stored. It goes to open chats directly and disappears after 5 seconds without a new signal.

Large groups multiply such events by themselves. Discord calculated in [2023](https://discord.com/blog/maxjourney-pushing-discords-limits-with-a-million-plus-online-users-in-a-single-server): if 1,000 people are online and each writes one message, that makes 1 million notifications; with 10,000 people it is 100 million. One of its remedies has the same idea as rule 1: about 90 % of the connections to large servers are *passive*, and they get much less.

### 6.6 Media, and end-to-end encryption

**Media** don't pass through the chat servers. The app asks for an upload URL, sends the file directly to object storage ([lesson 15](../01-fundamentals/15_storage_and_data_platforms.md)), and then sends a message with the media ID and a tiny preview. Receivers load the file through a CDN with a signed URL.

**Encryption in transit** (TLS) protects the way to the server; the server itself can read everything. With **end-to-end encryption** (E2EE) only the devices of the participants have the keys.

- Every *device* has its own key pair. The server distributes the public keys, including a stock of one-time keys, so that Ana can start a chat while Ben is offline.
- The keys change with every message (a **ratchet**). A key stolen today doesn't open yesterday's messages (**forward secrecy**), and after an attack the chat recovers (**post-compromise security**). Signal added protection against future quantum computers to this process in [October 2025](https://signal.org/blog/spqr/).
- In a one-to-one chat the sending device encrypts the message once **per receiving device**. In groups each member distributes one *sender key*, so that a message is encrypted only once. When somebody leaves, all remaining members need new keys. The IETF standard for large groups is [Messaging Layer Security (RFC 9420, 2023)](https://www.rfc-editor.org/rfc/rfc9420.html).

What changes in our design?

| Part | Without E2EE | With E2EE |
|---|---|---|
| Server storage | the history | encrypted messages until delivery; WhatsApp [deletes them afterwards](https://engineering.fb.com/2021/07/14/security/whatsapp-multi-device/) |
| New device | loads the history from the server | gets it encrypted from an old device or a backup |
| Search, spam filter | on the server | on the device, or based on reports and behaviour |
| Text in the push notification | written by the server | decrypted on the phone, or "new message" |

Routing, `seq`, update lists and receipts stay the same: they need to know *who* and *when*, not *what*. That is also the limit of the method. The server still sees who talks to whom.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the system does |
|---|---|---|---|
| Connection server dies | a few seconds "connecting…" | connection count drops, lease ends | reconnect with random delay, then `sync` |
| Session table lost | delayed messages; more pushes | lookup errors | connection servers write their entries again; the lists are complete |
| Message store slow | the clock instead of a tick | time to `ack` | the app repeats with the same `client_msg_id` |
| Delivery workers behind | one tick, late delivery | age of the oldest event | add workers; pause receipts and presence |
| One group is extremely active | others on the same partition slow down | events per conversation | limit the message rate per group and user ([lesson 11](../01-fundamentals/11_rate_limiting.md)) |
| Region fails | reconnect, then normal | everything | clients go to another region; conversations need a copy there |

**Watch** the time from `send` to `ack`, the time from `send` to `delivered` for online users, connections per server, reconnects per second, and the number of `sync` requests that found a gap. Robots that chat with each other all day measure what users really feel.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| WebSocket | long polling, SSE | both directions, little overhead | networks that block it: use polling as a fallback |
| Session table and direct call | topic per channel | small groups, simple | groups with thousands of online members |
| `seq` per conversation | time-ordered IDs | gaps are visible | one conversation too hot for one counter |
| One update list per user | ask per conversation | one question after a reconnect | huge channels: read these per channel |
| High-water mark for receipts | one row per message and member | 998 events become a few | the law demands proof for each message |
| Store, then `ack` | `ack` first, store later | "sent" is a promise | never for messages; fine for typing |
| History on the server | only on devices (E2EE) | new devices, search | privacy is the main feature |

## Visualize it

Ben's laptop was closed over the weekend. One exchange brings it up to date:

```mermaid
sequenceDiagram
    participant L as Ben's laptop
    participant G as Connection server
    participant U as User updates
    L->>G: connect with token
    G->>G: write the session entry
    L->>G: sync, last_update_seq 8123
    G->>U: Ben, everything after 8123
    U-->>G: 8124 to 8170
    G-->>L: messages, receipts, read marks in order
    G->>L: live update 8172
    Note over L: 8171 is missing
    L->>G: sync, last_update_seq 8170
    G-->>L: 8171 and 8172
    Note over L: 8172 is known already, ignore it
```

*Reading the diagram:* the session entry is written **before** the question about missed updates. In the other order, a message that arrives in between would be neither in the answer nor pushed. Update 8171 was lost on the way. The laptop notices the gap only because the numbers have no holes, and it repairs the gap with the same `sync` request. There is no special code for "network trouble", "laptop was closed" and "server crashed": all three end in the same question.

## Common mistakes

- **"A server can hold only 65,535 connections, because of the ports."** A connection is identified by four values, including the client's address and port. Memory and open-file limits decide. (The limit is real between *one* proxy address and *one* server address, so large proxies use several addresses.)
- **Confirming before storing.** The tick then means nothing after a crash.
- **Sorting by the phone's clock.** Use a server-side order per conversation.
- **Treating the push notification as the delivery.** Pushes can be lost, merged or switched off. They only wake the app.
- **Reconnecting at once.** Without a random delay, one failed server becomes a failed login service.
- **Presence for everybody.** Calculate it once, then restrict it to visible contacts.
- **Chat logic in the connection servers.** Every small change then disconnects millions.
- **A receipt row for each message and member.** One growing number per member is enough.

## Interview corner

**Q1. What if traffic grows 100×?**

<details><summary>Answer</summary>

Four billion connections need 25,000 connection servers at the same density, so first raise the density to a million or more and test failure behaviour. Messages, updates and sessions are partitioned by conversation or user and grow with the number of nodes. The system must be split into regions: users connect to the nearest one, each conversation has a home region that gives the `seq`, and messages between continents pay about 150 ms per round trip. I'd also split into independent cells, so that a bad release hits 1 % of the users and not all.
</details>

**Q2. Two people write at the same moment. Who is first?**

<details><summary>Answer</summary>

The one whose message gets the smaller `seq`, that is, the one processed first by the responsible chat server. It isn't necessarily the one who pressed the button first, and nobody can tell. What matters is that all devices show the same order. The sender's app shows its own message immediately and moves it if the `ack` says that another one came before.
</details>

**Q3. Can you guarantee exactly-once delivery?**

<details><summary>Answer</summary>

Not on the network: if a confirmation is lost, the sender can't know whether the message arrived. You must choose between "maybe lost" and "maybe twice". We choose repeat until confirmed, and give every message an ID that lets the receiver drop repetitions. The *effect* is exactly once, as long as the IDs are remembered: `client_msg_id` is stored with the message, and the device stores its last `update_seq` in the same transaction as the message.
</details>

**Q4. Why not one Kafka topic per conversation?**

<details><summary>Answer</summary>

There would be hundreds of millions of topics, most of them nearly always silent, and brokers are made for thousands of partitions, not for that. Instead, one topic with a few hundred partitions and the conversation ID as key: each conversation stays in order inside its partition, and workers scale with the partitions. The log transports events; the history belongs in the database, where it can be read by conversation.
</details>

**Q5. A user deletes a message "for everyone". How?**

<details><summary>Answer</summary>

It is a new event, not a removal: set the message's state to deleted, erase its text and media, and append an update "message 58 deleted" for every member. Online devices remove it immediately, offline devices during the next `sync`. A push that is already displayed can be withdrawn on a best-effort basis. Be honest: somebody may have read it or taken a screenshot, and with E2EE the deletion depends on the other apps obeying.
</details>

## Exercises

### Exercise 1 — a smaller company chat (easy)

A company with 30,000 employees wants its own chat. 80 % are connected during working hours, each sends 60 messages a day. How many connection servers do you need, how many messages per second, and which parts of the design would you leave out?

<details><summary>Solution</summary>

- **Connections:** 24,000. One server is enough; take **two or three** in different zones, so that one can fail.
- **Messages:** 1.8 million per day ÷ 10⁵ = 18/s, at peak 54/s; even with 10× peaks it's below 200/s.
- **Leave out:** the wide-column store (one relational database with a replica holds 1.8 M × 300 bytes = 540 MB per day), the event log with workers, and the session table: the three servers can send every message to each other through a simple publish/subscribe channel.
- **Keep:** store before `ack`, `client_msg_id`, `seq`, sync after a reconnect. These are questions of correctness and don't depend on size.
</details>

### Exercise 2 — what does the client do? (easy)

A device has `last_update_seq` = 40. It receives, in this order: 41, 43, 42, 43, 45. Describe its reaction to each.

<details><summary>Solution</summary>

- **41:** expected. Process it, remember 41.
- **43:** gap, 42 is missing. Keep 43 aside (or drop it) and ask `sync` after 41; wait a moment first, because 42 may only be late.
- **42:** the gap is closed. Process 42, then the waiting 43; remember 43.
- **43:** known. Ignore.
- **45:** gap again: ask for everything after 43.

The rule: process only the next number, ignore smaller ones, ask when there is a hole.
</details>

### Exercise 3 — moving a user between servers (medium)

Ben's phone changes from Wi-Fi to the mobile network. The old connection isn't closed properly: server 203 believes for another 60 seconds that it is alive, while the phone is already connected to server 88. What can go wrong, and how do you solve it?

<details><summary>Solution</summary>

**Problem 1: messages go to the dead connection.** The new connection overwrites the entry for the *same device ID*, so that the table says 88 from now on. Messages that were sent to 203 shortly before were never confirmed as delivered; the phone gets them through the `sync` that follows every connect.

**Problem 2: the late cleanup.** After 60 seconds server 203 notices the dead connection and deletes "Ben's phone" from the table, which now points to 88. Ben would be offline although he is connected. So delete **conditionally**: "remove the entry only if it still says connection 203-abc". Each connection needs its own ID.

**Problem 3: presence flickers.** The short interruption stays below the 60-second limit, so nobody sees it.
</details>

### Exercise 4 — live chat with 200,000 viewers (hard)

A live stream has 200,000 viewers in one channel, who write 100 messages per second in total. Show why the design above fails, and change it. (The live video beside this chat, and its moderation: [case 16](16_live_video_zoom_and_twitch.md), sections 6.8 and 6.9.)

<details><summary>Solution</summary>

**Why it fails:** 100 × 200,000 = **20 million deliveries per second**, more than 50 times the peak of the complete system. One update entry per user and message would also mean 20 million inserts per second. And nobody can read 100 messages per second.

**Changes:**

1. **No update lists, no receipts, no push.** Who comes later gets the latest 50 messages of the channel.
2. **Topic per channel.** Connection servers with viewers of this stream subscribe. With 2,000 viewers each, 100 servers get every message: 10,000 internal messages per second instead of 20 million lookups.
3. **Batches.** Each server sends its viewers one packet per second with the new messages: 200,000 packets per second in total, 2,000 per server.
4. **Selection.** Show at most about 20 messages per second, chosen at random or by role (moderators always). Each user may see a different selection. Your own message is always shown.
5. **Limits:** one message per user every few seconds.

**Trade-off:** a message can be missing for some viewers. In a private chat that would be a serious bug; here it is the feature that makes the channel readable. Different promises justify different systems, even inside one app.
</details>

## Recap

- Connection servers are stateful, so keep them simple, limit the connections per machine, and spread reconnects randomly.
- Store first, then confirm. Repeat until confirmed, and ignore what you already have.
- `client_msg_id` removes duplicates, `seq` orders a conversation, `update_seq` synchronises a device.
- One numbered update list per user turns every kind of interruption into the same question: "what came after N?"
- Receipts are a growing number per member. Presence goes only to those who are looking.
- The push notification wakes the app; it isn't the message.
- End-to-end encryption takes the content away from the server: storage, search and new devices must be solved differently, routing and order stay.

## Go deeper

- [Real-time messaging (Slack Engineering, 2023)](https://slack.engineering/real-time-messaging/) — channel servers, gateway servers and what happens when one is replaced.
- [Building mobile-first infrastructure for Messenger (Meta, 2014)](https://engineering.fb.com/2014/10/09/production-engineering/building-mobile-first-infrastructure-for-messenger/) — the ordered update queue with pointers.
- [How Discord stores trillions of messages (2023)](https://discord.com/blog/how-discord-stores-trillions-of-messages) — partitions, buckets, hot channels and a migration.
- [Maxjourney: pushing Discord's limits (2023)](https://discord.com/blog/maxjourney-pushing-discords-limits-with-a-million-plus-online-users-in-a-single-server) — fan-out to very large groups.
- [How WhatsApp enables multi-device capability (Meta, 2021)](https://engineering.fb.com/2021/07/14/security/whatsapp-multi-device/) — keys per device, client-side fan-out, encrypted history transfer.
- [The Messaging Layer Security (MLS) Protocol, RFC 9420](https://www.rfc-editor.org/rfc/rfc9420.html) — the standard for encrypted groups; read the introduction and the operating context.

**Next:** [lesson 06 — Notification system](06_notification_system.md).
