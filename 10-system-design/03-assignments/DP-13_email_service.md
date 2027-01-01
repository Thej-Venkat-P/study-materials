# DP-13 · E-mail service

**Combines:** lessons [06 — databases](../01-fundamentals/06_databases_in_system_design.md), [07 — partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [09 — queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [15 — storage](../01-fundamentals/15_storage_and_data_platforms.md) and [17 — search](../01-fundamentals/17_search_systems.md) · Full design problem · Difficulty: medium · ~60 min · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design a service like Gmail. It receives mail from the whole world, shows it grouped into conversations, finds any old mail in a moment, and keeps the spam away.

- **500 million mailboxes.** 200 million people open the app per day, ten times each.
- Each mailbox gets **20 wanted mails per day**. At least as many arrive that nobody wants.
- A mail has 10 KB of text. One in twenty has a file of 1 MB.

Targets:
- **No mail is lost** after we have accepted it, and none appears twice.
- A new mail is visible within **10 seconds**. The list of mails opens in less than 300 ms.
- **Search** in the own mailbox takes less than half a second, and it finds mails that are one minute old.
- The phone, the tablet and the browser show the same state: read, deleted, moved.

Out of scope: writing mails with several people, calendar, advertising, the training of the spam model.

**Deliver** (the minutes are a suggestion):
- requirements and estimates (10 min);
- data model and one diagram (15 min);
- deep dives: (a) accepting a mail without losing it, (b) conversations, (c) search and the unread counter (25 min);
- spam, failure modes and trade-offs (10 min).

## Rubric

**Basics**

- [ ] Partitions everything **by mailbox**, because nearly every request concerns only one.
- [ ] Separates the small rows (sender, subject, read or not) from the text and the files.
- [ ] Puts a queue between "accepted" and "delivered".
- [ ] Builds an inverted index for the search.

**Solid**

- [ ] Knows that the answer "250 OK" is a promise, and says what must be stored before it.
- [ ] Expects the same mail twice, and recognises it.
- [ ] Stores a file once, although three people got it.
- [ ] Changes "read" and the unread counter in one transaction.

**Strong**

- [ ] Builds conversations from the **ids in the header**, and handles mails that arrive in the wrong order.
- [ ] Gives each mailbox a numbered list of changes, so that a phone loads only what is new.
- [ ] Explains why a wanted mail in the spam folder is worse than a spam mail in the inbox.
- [ ] Treats sending as a separate problem: retries over days, and the reputation of our own addresses.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Write down five things that a user does in the app. How many mailboxes does each of them touch?
</details>

<details><summary>Hint 2 — the promise</summary>

The sending server waits for your "250 OK". After that, it deletes its copy. What happens if your server loses power one second later? What happens if the "250 OK" gets lost on the way?
</details>

<details><summary>Hint 3 — conversations</summary>

Two shops send you a mail with the subject "Invoice". And a friend changes the subject in the middle of a discussion. What else could connect the mails? Look at the headers of a reply.
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average)

| Question | Calculation | Result |
|---|---|---|
| Wanted mails | 500 M × 20 ÷ 10⁵ s, × 3 | 100,000/s, **300,000/s at peak** |
| At the door, with spam | twice as many | 600,000/s at peak |
| Opening the app | 200 M × 10 ÷ 10⁵ s, × 3 | 60,000/s at peak |
| Rows (sender, subject, flags) | 10 B × 300 bytes | 3 TB per day |
| Text, compressed | 10 B × 10 KB | 100 TB per day |
| Files, one copy per mailbox | 5 % × 10 B × 1 MB | 500 TB per day |
| Files, one copy per mail | 3 recipients per mail on average | **170 TB per day** |
| Search index of one mailbox, 5 years | 36,500 mails × 150 different words × 2 bytes | 11 MB |

*What the numbers decide:* each day 10 billion rows are written, but the app is opened only 2 billion times. So writing must be cheap. The files are the largest part and go into object storage. And no question needs more than one mailbox. So 500 million small, independent databases are a good picture of the system.

**2. API**

| Call | Notes |
|---|---|
| SMTP, port 25 | other servers deliver here; the protocol has been fixed for decades |
| `GET /threads?label=inbox&before=…` | 50 conversations, only from the small rows |
| `GET /threads/{id}` | the texts; files come later, with signed addresses |
| `POST /changes {changes: […]}` | read, delete, move; each with its own id, so that repeating does no harm |
| `GET /changes?since=8412` | everything that is new in this mailbox since change 8412 |
| `GET /search?q=…` | words, and filters such as `from:` and `before:` |

**3. Data model** (partition key = `user_id` everywhere)

- `mails(user_id, mail_id, thread_id, from, subject, first_words, time, unread, labels, body_key, file_keys)`
- `header_ids(user_id, header_id → thread_id)`, see section 6
- `labels(user_id, label, unread_count)`
- `changes(user_id, number, what)`, kept for 30 days
- object storage: texts (many mails packed into one large object) and files, each under the hash of its content

**4. High-level design**

```mermaid
flowchart TD
    W["Mail servers<br/>of the world"] -->|"SMTP"| R["Receiver<br/>checks the sender"]
    R -->|"store first,<br/>then 250 OK"| Q["Log of accepted mails<br/>three copies"]
    Q --> SP["Spam and virus check"]
    SP --> DL["Delivery<br/>one step per mailbox"]
    DL --> M[("Mailbox partition<br/>rows, threads,<br/>counters, changes")]
    DL --> O[("Object storage<br/>texts, files")]
    M -->|"changes"| IX["Index per mailbox"]
    M -->|"changes"| P["Push to the phones"]
    A["App"] --> M
    A --> IX
    A -->|"new mail"| OUT["Sender<br/>retries for days"]
    OUT --> W
```

*Reading the diagram:* everything above the delivery works with *mails*, everything below it with *mailboxes*. The mailbox partition is the truth. The index and the push only follow its list of changes, so they can be rebuilt at any time.

**5. Deep dive: accepting without losing**

In SMTP the answer `250 OK` moves the responsibility. Before it, the sending server must keep the mail and try again, usually [for at least 4 to 5 days](https://www.rfc-editor.org/rfc/rfc5321#section-4.5.4.1). After it, the mail is ours alone.

1. **Before the text arrives:** does the mailbox exist? Is this address known for spam? If the answer is no, refuse at once. That costs 1 KB instead of 1 MB.
2. **Take the text, write it to a log with three copies, and only then say `250 OK`.**
3. Everything else may take its time: virus check, spam model, delivery.

So a short failure of our whole service loses nothing, because the world waits and repeats. A protocol from 1982 gives us a free queue in front of the door.

The price: if our `250 OK` gets lost, the same mail comes again. Each mail has a `Message-ID`, but the sender chooses it, and a bad sender could use the id of another mail to hide it. So the key for "already delivered" is (mailbox, `Message-ID`, hash of the text). The delivery writes it in the same transaction as the row.

**Mail to 200 people of our service:** one entry in the log, one text, one file, 200 small rows in 200 partitions. Each row is one step, and a crash after 120 of them only means that 120 steps are repeated and recognised.

**6. Deep dive: conversations**

Which mails belong together? The subject isn't enough. Each reply names the ids of the earlier mails in the header `References`. But the mails don't arrive in the order in which they were written: a reply can be faster than the original. This program delivers six mails in all 720 possible orders and compares three rules:

```python
from itertools import permutations

# id, subject, ids of earlier mails that the header "References" names
MAILS = [("a", "Goa trip", []), ("b", "Re: Goa trip", ["a"]), ("c", "Re: Goa trip", ["a", "b"]),
         ("d", "Hotel (was: Goa trip)", ["a", "b"]), ("x", "Invoice", []), ("y", "Invoice", [])]
RIGHT = {frozenset("abcd"), frozenset("x"), frozenset("y")}


def by_subject(mails):
    thread = {}
    for mail, subject, references in mails:
        thread[mail] = subject.removeprefix("Re: ")
    return thread


def join_known_mail(mails):
    thread = {}
    for mail, subject, references in mails:
        known = [thread[r] for r in references if r in thread]
        thread[mail] = known[-1] if known else mail                    # the newest known one, or a new thread
    return thread


def join_all_ids(mails):
    parent, arrived = {}, []

    def root(x):
        while parent.setdefault(x, x) != x:
            x = parent[x]
        return x

    for mail, subject, references in mails:
        arrived.append(mail)
        for r in references:                                           # also ids that haven't arrived yet
            parent[root(r)] = root(mail)
    return {mail: root(mail) for mail in arrived}


for rule in (by_subject, join_known_mail, join_all_ids):
    right = 0
    for order in permutations(MAILS):
        groups = {}
        for mail, thread in rule(order).items():
            groups.setdefault(thread, set()).add(mail)
        right += {frozenset(g) for g in groups.values()} == RIGHT
    print(f"{rule.__name__:<16} right in {right:3} of 720 orders")
```

```text
by_subject       right in   0 of 720 orders
join_known_mail  right in 180 of 720 orders
join_all_ids     right in 720 of 720 orders
```

*What just happened:*
- **By subject** is always wrong here. It puts the invoices of two shops into one conversation, and it loses the mail with the changed subject.
- **Join a known mail** is right only if the very first mail `a` really arrives first, in one of four cases. If `b` comes before `a`, then `a` finds nothing that it belongs to: it names no other mail.
- **Join all ids** remembers also the ids of mails that *haven't arrived yet*. When `b` comes first, it connects `b` and `a`. Later `a` arrives and finds its place. This is [union–find](../../08-dsa/15_topological_sort_and_union_find.ipynb), and the order doesn't matter any more.

In the database this is the table `header_ids`. A new mail looks up all its ids, at most some dozens. If they belong to two conversations, these are joined: the rows of the smaller one get the other `thread_id`, and a change is written so that the phones learn it. A standard for mail servers describes the same idea with more rules for broken headers ([RFC 5256](https://www.rfc-editor.org/rfc/rfc5256)).

**7. Deep dive: search in one mailbox**

An index over all mails of the world would be wrong: each search would ask all partitions, and a bug could show the mails of others. So each mailbox has its **own small index**: word → list of mails. For "goa hotel", load two short lists and keep what is in both. The index has 11 MB, but a search reads only a few KB of it. So it can stay on SSD, and nobody needs 5 PB of memory.

- *Fresh:* new mails go into a small part in memory, and the large part is rebuilt once per day. A search asks both.
- *Order:* newest first. Nobody expects a clever order in their own mailbox, and it's cheap, because the lists are sorted by time.
- *Files:* the text inside of PDFs is indexed later, in the background.
- *Deleting:* a deleted mail is removed from the result by a look at its row, and from the index at the next rebuild.

**8. Deep dive: the unread counter**

Counting at each opening means reading thousands of rows, so we keep a number. Such numbers drift if they are changed twice or not at all: the phone repeats a request because the network was bad, and the counter shows −1. All rows of a mailbox are in one partition, so a normal transaction is possible:

```sql
BEGIN;
UPDATE mails  SET unread = false WHERE user_id = :u AND mail_id = :m AND unread;   -- changes 1 row or 0 rows
UPDATE labels SET unread_count = unread_count - :changed WHERE user_id = :u AND label = 'inbox';
COMMIT;
```

The second request changes 0 rows and subtracts 0. In addition, a job counts again when somebody opens a mailbox for the first time in a month.

**The same state everywhere.** Each transaction also adds a numbered entry to `changes`. The phone says "I know everything up to 8412" and gets the rest, a few hundred bytes. If it was off for longer than the list goes back, it loads the newest mails again from the beginning. The Gmail API [works in this way](https://developers.google.com/workspace/gmail/api/guides/sync): its list normally goes back at least one week.

**9. Spam**

- **At the door:** is the sender allowed to use this name? Three standards answer this: SPF (which servers may send for a domain), DKIM (a signature) and DMARC (what to do if both fail). Since 2024 Gmail asks large senders for all three, and for a spam rate [below 0.3 %](https://support.google.com/mail/answer/81126).
- **After accepting:** a model looks at text, links, files and the behaviour of the sender.
- **The user decides:** "this is spam" and "this isn't spam" are the best training data. They count first for this mailbox, and for others only if many people agree. Otherwise a group could block the mails of a competitor.

The two errors aren't equal. A spam mail in the inbox costs two seconds. A job offer in the spam folder can cost a job. So in doubt: inbox, with a warning. And never delete silently. What we have accepted is either in the inbox or in the spam folder, where it stays for 30 days.

**10. Failure modes**

| What breaks | What people see | Reaction |
|---|---|---|
| a mailbox partition has no leader | these people can't open their mails for some seconds | a copy takes over; new mails wait in the log |
| the spam check is down | new mails are late | after 5 minutes deliver with a simple check, and check again later |
| the index is late | search doesn't find the newest mails | show them from the newest rows, and say so |
| a large provider refuses our mails | sent mails don't arrive | slow down for this provider; find the accounts that send spam |
| a bug moves mails to the trash | panic | the list of changes can be played backwards; the texts are kept for 30 days |

**11. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| partition by mailbox | by mail | never; each screen would ask all partitions |
| one index per mailbox | one large index with a filter | a company that searches over all mailboxes, for example for a court |
| file stored once per mail | once in the whole system | saves more, but then the speed of an upload tells a stranger that we know this file ([case 22, exercise 4](../02-case-studies/22_object_storage.md#exercise-4--find-the-race-medium)) |
| ids decide about conversations | subject | mails from old programs without `References`: then subject *and* the same people *and* the same week |
</details>

## Follow-up questions

**1. The manager of a company with 50,000 people writes to everybody. What happens in your system?**

<details><summary>Answer</summary>

The mail is accepted once and stored once. Then 50,000 rows are written, each in another partition. At 300,000 deliveries per second at peak this is a sixth of a second of our work, so the writing is no problem. The reading is: 50,000 phones get a push in the same minute, and many open the same text and the same file. They come from a cache, because the key is the same for all. The real danger is "reply to all": 100 people who answer to 50,000 are 5 million rows, and then people ask by mail to be removed. So I limit who may write to very large groups, and the app asks "really to 50,000 people?".
</details>

**2. "Undo send" gives the user ten seconds to take a mail back. How does it work?**

<details><summary>Answer</summary>

A mail that has left can't be taken back, because it's on a server of somebody else. So the app shows "sent", but the server keeps the mail for ten seconds with the state `waiting` and a time. A job takes the due ones and sends them. "Undo" changes the state from `waiting` to `draft`, and the job changes it from `waiting` to `sending`. Both are conditional updates on the same row, so exactly one of them wins. If "undo" comes too late, it changes 0 rows, and the app must say honestly that the mail is gone.
</details>

**3. Customers want end-to-end encryption: not even we can read the mails. What stops working?**

<details><summary>Answer</summary>

Everything that needs the text on the server: search, the spam model, the virus check, the first words in the list, and the push message with the subject. Some things can move to the phone: it can build the index itself, but then it must load all mails once, and the browser has to do it again. Spam must be judged by the sender, the time and the number of recipients alone. The ids in the headers stay readable, because we need them for delivery and conversations, so we'd still know who writes to whom. And if the user loses the key, all mails are lost; "reset password" doesn't help any more. I'd offer it as a choice per mail or per account, and not as the default.
</details>

## More practice

- [RFC 5321 — Simple Mail Transfer Protocol](https://www.rfc-editor.org/rfc/rfc5321) — read section 4.5.4 about retries and section 6.1 about the responsibility after "250 OK".
- [RFC 8621 — JMAP for Mail](https://www.rfc-editor.org/rfc/rfc8621) — a modern protocol between app and mail server: conversations, labels, and "what has changed since state x?". A very good API to learn from.
- [Synchronize clients with Gmail](https://developers.google.com/workspace/gmail/api/guides/sync) — the numbered list of changes in practice.
- [06 — Notification system](../02-case-studies/06_notification_system.md) — the push to the phones, and how to avoid sending it twice.
