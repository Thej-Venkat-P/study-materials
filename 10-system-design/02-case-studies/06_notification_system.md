# Notification system — the right message, once, on the right channel, at a decent hour

**10 · System design › Case studies · Lesson 06** · ~90 min · Level: Core · Prerequisites: [message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [API design](../01-fundamentals/10_api_design.md), [rate limiting](../01-fundamentals/11_rate_limiting.md) · updated: 2026-12-26

## What you'll learn

- Design one platform that sends push, SMS, e-mail and in-app messages for all services of a company.
- Keep login codes fast while a campaign to 30 million people is running.
- Decide **whether** to send: preferences, quiet hours, limits per user, grouping.
- Handle providers that are slow, reject requests, or don't answer, and explain why "exactly once" is impossible here.
- Send at a planned time and to millions of recipients without hurting other traffic, or your own shop.
- Say what "delivered" really means on each channel.

## Big picture

Every service of a company wants to tell the user something: "your parcel is on its way", "your login code is 481 920", "20 % off this weekend". If each team talks to the e-mail and push providers itself, you get six different unsubscribe links, no common limits, and a user who receives nine messages on one evening.

Think of the mail room of a large office. Departments hand in letters. The mail room knows the addresses, puts urgent letters on top, refuses advertising for people who don't want it, chooses the courier, and keeps a list of what went out. It doesn't write the letters, and it doesn't deliver them itself.

Try the problem yourself for 45 minutes first: 100 million users, 200 million notifications a day, four channels, login codes within 2 seconds, and campaigns to 30 million people.

What makes this system special: the last step belongs to **somebody else**. Apple, Google, telephone companies and mailbox providers decide how fast you may send and whether the message arrives, and they tell you little about it. And unlike most systems, sending *less* is often the better result: a user who switches notifications off is lost for good.

## 1. Requirements

**Functional**

1. A service reports an event for a user; the platform chooses channels, language and text.
2. Channels: push, SMS, e-mail, and an inbox inside the app.
3. Users choose per category and channel what they want, and set quiet hours.
4. Messages can be planned for later; campaigns go to millions of users.
5. The state of every message can be looked up.

**Non-functional**

| Quality | Critical (login code, fraud alert) | Transactional (order shipped) | Promotional |
|---|---|---|---|
| Handed to the provider | p99 within 2 s | p99 within 30 s | inside the campaign's time window |
| Loss after acceptance | not allowed | not allowed | rare loss acceptable |
| Duplicates | tolerable | rare | very rare |
| Preferences and quiet hours | mostly ignored | respected | strictly respected |

The API that accepts notifications is available 99.95 % of the time. An opt-out takes effect immediately, also for campaigns that are already running.

**Out of scope:** the editor for marketing texts, choosing the audience with machine learning, chat (that is [case study 05](05_chat_and_messaging.md)).

**Questions you would ask**

- *What may be lost, and what may be sent twice?* A missing login code is worse than two; for advertising it is the other way round.
- *Who decides the channel, the calling service or the platform?* We say the platform.
- *How large and how sudden are campaigns?* They, not the average, size the system.

## 2. Estimates

Assumptions: 200 million notifications per day, half of them promotional; 70 % push, 28 % e-mail, 2 % SMS; 1.5 devices per user. One day ≈ 10⁵ s, peak = 3 × average.

| Quantity | Calculation | Result |
|---|---|---|
| Accepted notifications | 200 M ÷ 10⁵ | 2,000/s, 6,000/s at peak |
| Push messages | 140 M × 1.5 devices ÷ 10⁵ | 2,100/s, **6,300/s at peak** |
| E-mails | 56 M ÷ 10⁵ | 560/s, 1,680/s at peak |
| SMS | 4 M ÷ 10⁵ | 40/s, 120/s at peak |
| One campaign | 30 M users × 1.5 devices | **45 million pushes** |
| History for 90 days | 200 M × 500 bytes × 90 | 9 TB, 27 TB with 3 copies |
| Status events | 4 per notification | 8,000/s, 24,000/s at peak |
| SMS cost | 4 M × $0.02 (assumed; it differs by country) | $80,000 per day, **$29 million per year** |

**What the numbers decide:**

- The daily load is modest. A handful of servers and a partitioned database suffice.
- The campaign is the problem. Google's push service allows [600,000 messages per minute](https://firebase.google.com/docs/cloud-messaging/throttling-and-quotas) per project by default, that is 10,000 per second. 45 million pushes at this speed take **75 minutes**. If a login code waits in the same queue behind them, it arrives after 75 minutes instead of 2 seconds.
- SMS is 2 % of the messages and probably the largest bill. Send it only when it is needed.
- Tracking produces more events than sending, so it gets its own path.

## 3. API

```text
POST /v1/notifications
     { idempotency_key, user_id, type: "order_shipped",
       data: { order_id, carrier }, send_at?, expires_at? }     → 202 { notification_id }

GET  /v1/notifications/{id}                                     → state per channel

POST /v1/campaigns
     { template, audience_id, window: { start, end } }          → 202 { campaign_id }
POST /v1/campaigns/{id}/pause

GET  /v1/me/preferences        PUT /v1/me/preferences
GET  /v1/me/inbox?cursor=...

POST /v1/callbacks/{provider}                                   providers report states here
```

- The caller says **what happened**, not how to send it. There is no `channel` field. The type `order_shipped` is registered once with its category, priority, allowed channels and templates. A new channel then needs no change in 40 services.
- `202 Accepted` means: stored safely, will be processed. Nobody waits for Apple or a telephone company.
- `idempotency_key`, for example `order-8812-shipped`, makes a repeated call harmless.
- `expires_at` prevents nonsense: a login code valid for 5 minutes must not be sent after 20.

## 4. Data model

| Data | Key | Content |
|---|---|---|
| `types` | `type` | category, priority, channel order, lifetime |
| `templates` | `type`, `channel`, `language`, `version` | text with placeholders |
| `preferences` | `user_id` | per category and channel yes or no, quiet hours, time zone |
| `addresses` | `user_id`, `channel`, `address` | device token, e-mail or number; verified? still valid? |
| `suppressions` | `address` | "never send again": opt-outs, dead addresses, complaints |
| `notifications` | `user_id`, `notification_id` (ordered by time) | type, data, read or not; also the in-app inbox |
| `deliveries` | `notification_id`, `channel`, `address` | state, attempts, message ID of the provider |

**Which store?** `types` and `templates` are small and change rarely: a relational table, cached in every worker. `preferences` and `addresses` are read for each notification (6,000/s) and need correct updates: a relational database with a cache in front works. `notifications` and `deliveries` are written all the time and read by one key: a wide-column store, partitioned by user, with a TTL of 90 days.

**Templates have versions,** and the notification stores the version it used. Otherwise nobody can say next month what the customer has read. Render as late as possible, in the user's language, and check at registration that every placeholder has a value: "Hello {first_name}" on ten million phones is a classic accident.

## 5. High-level design

```mermaid
flowchart TD
    S["Services"] --> API["Notification API"]
    API --> DB[("Notifications")]
    CP["Campaigns and scheduler"] --> P3
    API --> P1["Lane 1<br/>critical"]
    API --> P2["Lane 2<br/>transactional"]
    API --> P3["Lane 3<br/>promotional"]
    P1 --> DE["Decision workers<br/>whether, where, when"]
    P2 --> DE
    P3 --> DE
    DE --> CQ["One queue per<br/>channel and lane"]
    CQ --> SE["Senders<br/>push, SMS, e-mail"]
    SE --> PR["Providers"]
    PR -->|"callbacks"| TR["Tracking"]
    TR --> DB
```

1. **The API** checks the request, stores the notification, and puts an event into the lane that belongs to its type. Both must happen or neither: an outbox ([lesson 09](../01-fundamentals/09_message_queues_and_streaming.md)) connects them.
2. **Decision workers** load preferences and addresses, decide *whether, where and when* to send, render the text, and create one job per address. The in-app inbox needs no job: it is a query on `notifications`.
3. **Senders** know one provider each: its protocol, its limits, its error codes. Only they need to change when you switch the provider.
4. **Tracking** receives the callbacks and updates the state.

Why split decision and sending? They fail for different reasons. The decision depends on our database, sending on a foreign company. If the SMS provider is down, only the SMS queue grows; push and e-mail continue.

**How many senders?** If a push call takes 100 ms and one process has 100 calls open at the same time, it sends 1,000 per second. Seven processes cover the peak of 6,300; take ten.

## 6. Deep dives

### 6.1 Login codes and campaigns in one system

| Idea | What happens |
|---|---|
| One queue | codes wait behind 45 million advertisements |
| One queue with priorities | better, but many brokers can't reorder, and slow campaign jobs still occupy all workers |
| **Separate lanes with separate workers** | a full lane 3 doesn't touch lane 1 |

**Decision:** three lanes from the API down to the senders. Each lane has its own queue and its own minimum of workers. Separate queues alone aren't enough: if all lanes share the provider's quota, a campaign can use it up. So the quota is divided as well. Of 10,000 pushes per second, 4,000 are reserved for lanes 1 and 2; that is more than their peak. The campaign gets 6,000 and needs 45 million ÷ 6,000 = 7,500 seconds, about two hours. That is what the campaign's `window` is for, and the marketing team should know the number.

The limiter for the quota is a shared token bucket per provider ([lesson 11](../01-fundamentals/11_rate_limiting.md)). Providers care about smoothness too: Google asks senders to [increase the rate over at least 60 seconds](https://firebase.google.com/docs/cloud-messaging/scale-fcm), and to avoid the minutes around the full and quarter hour, when everybody's planned jobs start.

### 6.2 Should this message be sent at all?

```mermaid
flowchart TD
    N["Notification"] --> E{"Expired, or<br/>cancelled?"}
    E -->|"yes"| X["Drop and record why"]
    E -->|"no"| C{"Critical?"}
    C -->|"yes"| SEND["Send now"]
    C -->|"no"| P{"Category and channel<br/>allowed by the user?"}
    P -->|"no"| X
    P -->|"yes"| Q{"Quiet hours?"}
    Q -->|"yes"| LATER["Plan for the end<br/>of the quiet hours"]
    Q -->|"no"| L{"Limit for today<br/>reached?"}
    L -->|"yes"| G["Drop, or collect<br/>for a summary"]
    L -->|"no"| SEND
```

**Check at the time of sending, not of accepting.** Between the two lie hours for a planned message. A user who has unsubscribed in the meantime must not get it.

**Quiet hours** belong to the user's local time. Store the time zone by name (`Asia/Kolkata`), not as "+5:30", because many zones change their offset twice a year. When the quiet hours end, don't release everything at 08:00:00; spread it over some minutes. In some countries the hours are law: in the USA, telephone advertising is forbidden [before 8 a.m. and after 9 p.m.](https://www.law.cornell.edu/cfr/text/47/64.1200), local time of the person called. Ask a lawyer about each country, not an engineer.

**Limits per user:** for example at most 2 promotional messages a day, and a pause of 4 hours between them. Two workers could read "1 today" at the same moment and both send. Avoid the race by partitioning the lane by `user_id`: one worker at a time handles a user. That also keeps the user's messages in order.

**Choosing the channel** saves money and nerves. A sensible order for "order shipped": push, if there is a valid device; otherwise e-mail; never SMS. For a login code: SMS or push, then the other one if nothing is confirmed within 20 seconds.

**Grouping.** "Ana, Ben and 14 others liked your photo" replaces 16 messages. Hold the first event for a few minutes, collect those with the same `group_key`, and send one. LinkedIn describes a complete system of this kind, *Air Traffic Controller* ([2018](https://www.linkedin.com/blog/engineering/messaging-notifications/air-traffic-controller-member-first-notifications-at-linkedin)): partitioned by member, more than a billion requests per day, with grouping, channel choice and the best time to send. The company reports that complaints were halved.

### 6.3 Providers fail: retries and duplicates

First sort the answer. The wrong reaction to an error is worse than the error:

| Answer | Meaning | Reaction |
|---|---|---|
| success | the provider has taken it over | store its message ID |
| 400, "invalid payload" | our mistake | don't retry; alarm |
| 401, 403 | our key is wrong or expired | stop this sender; alarm |
| 404 or 410, "unregistered" | the app was removed from the device | mark the token as invalid, never use it again |
| 429 | too fast | wait as long as `Retry-After` says, slow down the whole sender |
| 500, 503 | the provider has a problem | retry with growing, random delays |
| **timeout** | **unknown** | see below |

Retries stop at `expires_at` or after a fixed number. What remains goes to a dead-letter queue that somebody looks at. If most calls fail, a **circuit breaker** stops the attempts for a while and, for SMS and e-mail, switches to a second provider ([lesson 12](../01-fundamentals/12_resilience_patterns.md)). For push there is no second provider: only Apple can wake an iPhone.

**Where do duplicates come from?** From three places, with three remedies:

1. *The service calls twice.* The `idempotency_key` is stored with a unique constraint; the second call gets the first answer.
2. *The queue delivers a job twice.* Before sending, the worker changes the row in `deliveries` from `queued` to `sending`, on the condition that it is still `queued`. Only one worker succeeds.
3. *The provider didn't answer.* Perhaps the message was sent and only the answer got lost. **Nobody can know.** If the worker crashes after the call and before it stores the result, the situation is the same.

The third case can't be solved, only decided:

- **Critical and transactional:** send again. Two codes are better than none. Use the same code again, not a new one, so that both are valid.
- **Promotional:** don't send again.
- **Push has an extra help:** give both attempts the same collapse ID, and the phone shows only one message, because the second replaces the first.

"We guarantee exactly once" is therefore a wrong answer in the interview. The right one: at least once for important messages, at most once for advertising, and duplicates made as rare and as harmless as possible.

### 6.4 Push is a hint, not a transport

A push message passes through Apple's service (APNs) or Google's (FCM). Some properties are often overlooked:

- The app receives a **token** for each installation. Tokens change after a new installation or a new phone. The app reports its token at every start; the platform deletes tokens that the provider calls invalid.
- **Best effort.** [Apple's documentation](https://developer.apple.com/documentation/usernotifications/sending-notification-requests-to-apns) says so: messages may be reordered or throttled, and for a device that is offline only **one** message per app is stored, for up to 30 days. Google keeps messages for [up to 28 days](https://firebase.google.com/docs/cloud-messaging/customize-messages/setting-message-lifespan).
- **Small.** 4 KB of content. No secrets, because the text appears on a locked screen.
- **Voluntary.** On iPhones, and since [Android 13](https://developer.android.com/develop/ui/compose/notifications/notification-permission) also on newly installed Android apps, notifications are off until the user agrees.

**The consequence:** important information must also be in the **in-app inbox**, which comes from our own database. The push says "something is new", the app loads the truth. If five pushes were merged into one while the phone was off, nothing is lost.

E-mail has other rules. Mailbox providers judge the sender by its reputation. Since February 2024, Google demands from everybody who sends 5,000 or more messages per day signed mail (SPF, DKIM, DMARC), unsubscribing with one click, and a spam rate that stays below 0.1 % and [never reaches 0.3 %](https://support.google.com/a/answer/81126). So use **different domains or subdomains for advertising and for receipts**: a bad campaign must not push password resets into the spam folder.

### 6.5 Later, and to millions

**Planned messages.** A table is partitioned by the minute in which messages are due. Every minute a scheduler takes the partition and moves the entries into their lane. If it crashes, a second one takes over the lease and repeats the partition; the `deliveries` check stops duplicates. ([Case study 12](12_distributed_job_scheduler.md) designs such a scheduler in detail.)

**Campaigns.** "Send to 30 million" must not become 30 million rows in one transaction:

1. The audience is a stored list or query. A splitter cuts it into pages of 1,000 users and writes 30,000 small jobs. Its progress is stored after each page, so that it can continue after a crash.
2. Decision workers check the preferences for each user **at the moment of sending**.
3. The rate limiter for lane 3 sets the speed. `pause` stops the splitter and the workers of this campaign within seconds.
4. Start with 1 % of the audience, and look at errors and complaints before you release the rest.

Then ask what the campaign does to the **rest of the company**. If 10 % of 30 million people open the shop within 10 minutes, that is 5,000 additional visits per second. Slow sending protects the shop, and "9 a.m. local time" spreads the wave over the time zones.

### 6.6 What does "delivered" mean?

| Channel | What the provider reports | What it doesn't tell you |
|---|---|---|
| Push | "accepted" | whether it was displayed; the app itself must report "shown" and "opened" |
| SMS | often "delivered to the phone" | whether it was read; some networks report nothing |
| E-mail | "accepted by the mail server", bounces, complaints | inbox or spam folder; opens are unreliable, because [Apple Mail](https://www.apple.com/newsroom/2021/06/apple-advances-its-privacy-leadership-with-ios-15-ipados-15-macos-monterey-and-watchos-8/) and others hide them |
| In-app | everything: it is our own app | – |

Callbacks arrive late, twice and in the wrong order ("opened" before "delivered"). So the state only moves **forward**, as the diagram in [Visualize it](#visualize-it) shows. The raw events go into the event log and from there into the analytics store. They must never slow down the sending.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the system does |
|---|---|---|---|
| SMS provider down | codes come late | success rate per provider, not only overall | circuit breaker, second provider; offer e-mail or push on the login page |
| Push provider slow | late messages | age of the oldest job per lane | lanes 1 and 2 keep their share; lane 3 waits |
| A service sends in an endless loop | spam | rate per type and caller | limit per caller; stop the type with one switch |
| Wrong template in a campaign | embarrassing texts | 1 % start, complaints | `pause`, correct, continue |
| Preference database down | nothing | errors in the decision step | critical: send anyway. Promotional: wait. **Never treat "unknown" as "yes"** |
| Complaints rise | e-mails land in spam | spam rate of the mailbox providers | stop promotional mail, clean the list |

**The best alarm** is a robot user per channel and country: every minute it requests a login code and measures the time until the code arrives on a real device. It notices what no provider reports.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| Central platform | each team sends itself | common limits, one opt-out, one tracking | a single product with one channel |
| Caller sends an event type | caller chooses the channel | rules stay in one place | special cases such as legal letters |
| Lanes with own workers and quota | one priority queue | a campaign can't block codes | very low volume |
| Repeat after a timeout (important messages) | don't repeat | a missing code locks the user out | sending twice costs money or causes harm |
| Checks at sending time | at acceptance | opt-outs count at once | never for advertising |
| Two SMS providers | one | no single point of failure on the login path | SMS isn't critical for you |
| Buy the last step | operate your own mail or SMS servers | reputation and contracts are hard to build | enormous volume and a specialised team |

## Visualize it

The life of one delivery (one notification, one channel, one address):

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Suppressed : not allowed or expired
    Queued --> Sending : one worker claims it
    Sending --> Accepted : provider says yes
    Sending --> Queued : retry later
    Sending --> Unknown : no answer
    Sending --> Failed : invalid address
    Unknown --> Queued : important message
    Unknown --> Failed : advertising
    Accepted --> Delivered : callback
    Accepted --> Failed : bounce
    Delivered --> Opened : app or link reports it
    Suppressed --> [*]
    Failed --> [*]
    Opened --> [*]
```

*Reading the diagram:* only two arrows go backwards, both to `Queued`, and both are limited by `expires_at` and by the number of attempts. After `Accepted` the states only move forward: if "opened" arrives before "delivered", the delivery jumps to `Opened`, and the late "delivered" is ignored. `Unknown` deserves its own state. Many designs hide it inside "failed", and then nobody can say how often users were bothered twice. Finally, `Suppressed` is a success, not an error: the system did what the user asked for.

## Common mistakes

- **One queue for everything.** The first campaign delays all login codes.
- **Separate queues, but a shared provider quota.** The lanes meet again at the last step. Divide the quota too.
- **Promising exactly-once.** A timeout from the provider makes it impossible. Say which side you choose for which category.
- **Retrying every error.** Retrying "unregistered" or "invalid" wastes quota and harms the reputation.
- **Checking preferences when the campaign is created.** People who unsubscribe during the two hours still get the message.
- **Quiet hours in server time,** or with a fixed offset instead of a named time zone.
- **Treating "accepted" as "read".** Know what each channel reports.
- **Forgetting old tokens and dead addresses.** Remove them at the first permanent error; Amazon's mail service, for example, recommends a [bounce rate below 2 %](https://docs.aws.amazon.com/ses/latest/dg/reputationdashboardmessages.html).

## Interview corner

**Q1. What if traffic grows 100×?**

<details><summary>Answer</summary>

Our own part scales by adding partitions and workers: 600,000 notifications per second, partitioned by user. The limits are outside: provider quotas must be negotiated or divided over several accounts, and 5.6 billion e-mails a day need a reputation that was built up slowly. I would first ask why there are 100× more messages per user or whether there are 100× more users. In the first case, grouping and limits are the better answer than servers. The tracking events (2.4 million per second at peak) need sampling or aggregation.
</details>

**Q2. The user gets the login code twice. Bug or design?**

<details><summary>Answer</summary>

Design, in rare cases: after a timeout the system repeats, because a missing code locks the user out. It must be harmless, so both messages contain the same code. I would measure how often it happens. If it is above some tenths of a percent, the timeout is probably shorter than the provider's normal response time.
</details>

**Q3. How do you stop a campaign that has a mistake in the text?**

<details><summary>Answer</summary>

`pause` sets a flag on the campaign. The splitter stops producing jobs, and every worker checks the flag before each batch, with a cache of a few seconds. Jobs that are queued already are dropped as "suppressed: campaign stopped". What the provider has accepted is gone; a push can be replaced with a corrected one by using the same collapse ID. The 1 % start limits the damage in the first place.
</details>

**Q4. Should the order service call the platform synchronously or publish an event?**

<details><summary>Answer</summary>

Prefer the event: the order service publishes "order shipped" for everybody, and the notification platform subscribes. Then an outage of the platform can't delay orders, and nothing is lost, because the event waits in the log. The synchronous API stays for cases in which the caller needs an answer now, such as the login page that must know whether a code is on its way.
</details>

**Q5. How do you prevent somebody from using your login page to send thousands of SMS?**

<details><summary>Answer</summary>

This fraud exists: attackers request codes for expensive numbers and earn a share of the fee. Limit per phone number, per account, per IP address and per number range (for example 5 codes per hour and number), and set a daily budget per country with an alarm. Block countries in which you have no customers. Watch the share of codes that are actually entered: if it drops for one range, block it. Offer an authenticator app or passkeys, which cost nothing per login.
</details>

## Exercises

### Exercise 1 — one emoji (easy)

An SMS has room for 160 characters in the standard alphabet (GSM-7), but only 70 as soon as one character is outside of it. Longer texts are split into parts of 153 or 67 characters, and each part is billed ([Twilio's explanation](https://www.twilio.com/docs/glossary/what-sms-character-limit)). A text of 150 characters is sent 4 million times a day at $0.02 per part. Marketing adds one emoji. What does it cost?

<details><summary>Solution</summary>

- **Before:** 150 ≤ 160, one part: 4 M × $0.02 = $80,000 per day.
- **After:** the text has 151 characters or more and now uses the 70-character alphabet, so it is split into parts of 67: 151 ÷ 67 = 2.3, which means **3 parts**: $240,000 per day.

One emoji costs $160,000 per day. So the template editor should show the number of parts, and the registration should refuse SMS templates that exceed a limit *after* the longest possible values are filled in.
</details>

### Exercise 2 — what do you do with this answer? (easy)

Choose the reaction: (a) push, 410 "unregistered"; (b) e-mail, "mailbox full"; (c) SMS timeout for a login code; (d) push, 429 with `Retry-After: 30`; (e) timeout for "20 % off"; (f) 401 for every call since 14:02.

<details><summary>Solution</summary>

- **(a)** Mark the token as invalid; try the next channel if the message is important.
- **(b)** A temporary ("soft") bounce: retry a few times over a day. If it happens for weeks, suppress the address.
- **(c)** Unknown state, critical: send again with the *same* code, perhaps through the second provider.
- **(d)** Pause this sender for 30 seconds, not only this message, then continue slowly.
- **(e)** Unknown state, advertising: don't repeat.
- **(f)** Our credentials expired or were revoked. Stop, alarm a person, keep the jobs. Retrying doesn't help, and marking messages as failed would lose them.
</details>

### Exercise 3 — the popular photo (medium)

A photo gets 10,000 likes in one hour. The rule "one message per like" is unacceptable. Design the grouping: what is stored, when is something sent, what does the text say, and how does it look on a phone that was switched off?

<details><summary>Solution</summary>

- **Key:** `like:photo-77`. All events with this key go to the same worker (partitioned by recipient).
- **State:** the number of likes since the last message, two or three names, the time of the last message. In memory with a durable copy, so that a crash doesn't lose the group.
- **Timing with growing pauses:** the first like after 1 minute ("Ana likes your photo"), then after 10 minutes, then after 1 hour, then once a day. That gives about 3 messages in the first hour instead of 10,000.
- **Text:** "Ana, Ben and 412 others". Count people, not events: like, unlike and like again is one.
- **On the phone:** use the group key as the collapse ID, so that a new message replaces the old one. A phone that was off shows only the last state.
- **Inbox:** one entry for the photo that is updated, not one per message.
- The daily limit applies as well: the group counts as one message.
</details>

### Exercise 4 — the flash sale (hard)

Marketing wants to inform 50 million users at 12:00 about a sale that starts at 12:00, "all within 10 minutes". 10 % will open the app during that time. Calculate the load, say what is impossible, and propose something better.

<details><summary>Solution</summary>

**The load.** 50 M × 1.5 devices = 75 million pushes in 600 seconds = **125,000 per second**, more than twelve times the quota of 10,000. Even if Google agreed: 5 million people open the app within 10 minutes, 8,300 per second, and with 5 API calls each about 42,000 requests per second on top of normal traffic. The shop would probably fail before the push system does.

**Proposal:**

1. **Send before, not at the start.** With 6,000 per second, 75 million take about 3.5 hours. Announce between 8:00 and 11:30: "the sale starts at 12:00".
2. **Let the phone do the timing.** Send a silent message in advance; the app creates a *local* notification for 12:00. Many phones will miss the silent one, because these are delivered with low priority, so this is an addition and not the plan.
3. **Several waves.** Loyal customers at 12:00, others at 12:30 and 13:00. That spreads the load on the shop.
4. **Prepare the shop:** the sale page from a CDN, a waiting room for the checkout, more servers *before* 12:00. ([Case 18](18_online_shop_and_flash_sales.md) designs this shop, and section 6.7 the waiting room.)
5. **Reserve lanes 1 and 2:** people who log in need codes at exactly this moment. Expect more of them than usual.

**What to tell marketing:** "All within 10 minutes" isn't what they need. They need that everybody *knows* about 12:00, and that the shop works at 12:00.
</details>

## Recap

- One platform decides whether, where and when; the services only report what happened.
- Lanes separate critical, transactional and promotional messages, with own queues, own workers and an own share of the provider quota.
- Check preferences, quiet hours and limits at the moment of sending. Not sending is often the right result.
- Sort errors before retrying. A timeout means "unknown", and then you choose between twice and never.
- Push is a best-effort hint; the in-app inbox holds the truth.
- Campaigns are paged, throttled, stoppable, and start with 1 %. They also create load on your own product.
- "Accepted", "delivered" and "read" are three different facts, and no channel except your own app reports all of them.

## Go deeper

- [Air Traffic Controller: Member-First Notifications at LinkedIn (2018)](https://www.linkedin.com/blog/engineering/messaging-notifications/air-traffic-controller-member-first-notifications-at-linkedin) — grouping, channel choice and limits for each member, as stream processing.
- [Best practices when sending FCM messages at scale](https://firebase.google.com/docs/cloud-messaging/scale-fcm) — ramping up, retries and quotas, directly from the provider.
- [Sending notification requests to APNs](https://developer.apple.com/documentation/usernotifications/sending-notification-requests-to-apns) — priority, expiry, collapse IDs and what "best effort" means at Apple.
- [Email sender guidelines (Google)](https://support.google.com/a/answer/81126) — the rules for bulk mail: authentication, unsubscribing, spam rates.
- [Timeouts, retries and backoff with jitter (Amazon Builders' Library)](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/) — how to repeat calls without making an outage worse.

**Next:** [lesson 07 — Video streaming platform](07_video_streaming_platform.md).
