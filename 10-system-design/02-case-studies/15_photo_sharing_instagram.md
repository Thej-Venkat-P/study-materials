# Photo sharing: Instagram — heavy pictures, stories that vanish, and counters for a star

**10 · System design › Case studies · Lesson 15** · ~120 min · Level: Core · Prerequisites: [news feed](04_news_feed.md), [CDN and edge](../01-fundamentals/05_cdn_and_edge.md), [queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [unique IDs and clocks](../01-fundamentals/19_unique_ids_and_clocks.md) · updated: 2027-01-01

> **Before you read:** do [DP-02 · Photo sharing](../03-assignments/DP-02_photo_sharing_instagram.md) with a timer (60 minutes). It is the same product with a smaller task: photos, feed pages and likes. Compare with its reference outline, then come back. This lesson uses the same numbers and goes further: stories, comments, the explore page, IDs and private accounts.

## What you'll learn

- Let phones upload directly to object storage with a **pre-signed address**, and make that safe.
- Design **stories** that end after exactly 24 hours, although databases, files and caches delete much later.
- Order the story rings and remember what each viewer has seen, with a few bytes per author.
- Keep **likes, comments and counters** fast and honest when a star posts.
- Build the **explore page** as a funnel that is mostly computed in advance.
- Put the **shard number inside the ID**, so that an ID leads to its row.
- Protect **private accounts** when the pictures come from a CDN that knows nothing about followers.

## Big picture

Think of a large photo shop with a gallery. The pictures are big and heavy, and they stay in a warehouse. The catalogue is small: who took the picture, when, and what is written below it. Visitors look at the catalogue all day, but they see the pictures on copies that hang in branch offices near their homes. Nobody would carry the original from the warehouse for each visitor.

A photo-sharing system has the same split: **a little metadata that must be correct, and a lot of bytes that must be near.** Everything else follows from it. Instagram is one of the largest systems of this kind. In September 2025, Meta [announced 3 billion users per month](https://techcrunch.com/2025/09/24/instagram-now-has-3-billion-monthly-active-users-will-test-features-to-help-users-control-their-feeds). We design for a smaller one with 100 million users per day, because the decisions are the same and the numbers are easier to check.

What makes this system special:

| Property | Consequence |
|---|---|
| A photo is 2,000 times larger than its description | two separate paths: bytes go to object storage and the CDN, never through the app servers |
| A photo never changes after the upload | copies can be cached for a very long time. But taking one back is hard |
| A story lives for 24 hours | the system must *forget* in time, and forgetting is harder than storing |
| One star gets millions of reactions in minutes | one row, one partition or one counter becomes the bottleneck |
| Some accounts are private | the CDN must refuse strangers without asking us for each picture |

**Not our topic here:** *which* posts are in the home feed, and how they get there. [Case study 04](04_news_feed.md) designs push, pull and the treatment of celebrities. We use it as a ready service that returns post IDs. Videos need the longer pipeline of [case study 07](07_video_streaming_platform.md).

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| How many users, and how many photos does one look at? | 100 million per day, 100 photos in the feed |
| Photos only, or videos too? | design the photos; say where videos differ |
| Must a story disappear after exactly 24 hours? | for viewers yes, to the minute. The author keeps a private archive |
| Who may see who viewed a story? | only the author |
| How exact must the number of likes be? | a few seconds old is fine; it must not drift for ever |
| Are there private accounts? | yes, and this is a promise, not a wish |

**Functional requirements**

1. Upload a photo with a caption. Followers see it in their feed.
2. Publish a **story**: a full-screen picture that disappears after 24 hours. A ring around the profile picture shows that there is something new.
3. Like and comment.
4. Open a profile: a grid of small pictures.
5. Open the **explore page**: photos of accounts that the user doesn't follow.
6. Make an account private: only accepted followers see its photos and stories.

**Non-functional requirements** (the first four as in DP-02)

- **Upload:** the author sees the photo at once, and 95 % of uploads are ready for followers within **10 seconds**. A confirmed photo is never lost.
- **Feed page:** data in less than 200 ms at p99, the two pictures of the first screen within 1 second at 10 Mbit/s.
- **Likes:** once per user and photo; the number may be **10 seconds** old, my own like is visible immediately.
- **Delete:** our servers and the CDN stop delivering within **1 minute**.
- **Stories:** never visible later than 1 minute after their end.
- **Privacy:** somebody who is removed as a follower can't open new pictures, and old addresses stop working within an hour.

**Out of scope:** home feed ranking, direct messages ([case 05](05_chat_and_messaging.md)), notifications ([case 06](06_notification_system.md)), live video, shopping, advertising.

## 2. Estimates

One day ≈ 10⁵ s, peak = 3 × average, decimal units.

| Quantity | Calculation | Result |
|---|---|---|
| Photo uploads | 100 M × 0.2 ÷ 10⁵ | 200/s, **600/s at peak** |
| Photo views in the feed | 100 M × 100 ÷ 10⁵ | 100,000/s, **300,000/s at peak** |
| Likes | 100 M × 20 ÷ 10⁵ | 20,000/s, **60,000/s at peak** |
| Comments | 100 M × 1 ÷ 10⁵ | 1,000/s, 3,000/s at peak |
| Story pictures uploaded | 100 M × 0.5 | 50 M per day, **1,500/s at peak** |
| Story pictures viewed | 100 M × 60 ÷ 10⁵ | 60,000/s, **180,000/s at peak** |
| App starts (each loads the row of rings) | 100 M × 10 ÷ 10⁵ | 10,000/s, 30,000/s at peak |
| Explore pages of 24 photos | 100 M × 1 ÷ 10⁵ | 1,000/s, 3,000/s at peak |

Storage and bandwidth:

| Quantity | Calculation | Result |
|---|---|---|
| Photos, stored | 20 M × 2.43 MB (original and three sizes) | 48.6 TB/day, **17.7 PB/year** before copies |
| Stories, visible at any time | 50 M × 300 KB | **15 TB**, and it doesn't grow |
| Stories, private archive | 50 M × 300 KB × 365 | 5.5 PB/year, rarely read |
| Feed pictures, delivered | 300,000/s × 100 KB × 8 | 240 Gbit/s at peak |
| Story pictures, delivered | 180,000/s × 300 KB × 8 | **432 Gbit/s at peak** |
| Photo rows | 20 M × 1 KB | 7.3 TB/year |
| Likes | 2 billion × 50 bytes | 36.5 TB/year |
| Comments | 100 M × 300 bytes | 11 TB/year |

**What the numbers decide**

- **Stories are the largest traffic and the smallest storage.** They fill the whole screen, so each picture has 300 KB. But they vanish, so 15 TB are enough for all visible ones. Spend your effort on delivery and on expiry, not on storage.
- **672 Gbit/s must come from a CDN.** With a hit ratio of 95 % our own storage delivers 34 Gbit/s.
- **Likes are the largest stream of writes,** 100 times more than photos. They need a store of their own.
- **No relational node stands 60,000 inserts per second** (a few thousand are normal). Photo rows are only 600 per second, but 7.3 TB per year. So both are partitioned, for different reasons.

## 3. API

```text
POST   /v1/photos             { caption, bytes, checksum, client_id }
                              → 201 { photo_id, upload_url, expires_in: 900 }
PUT    <upload_url>           the bytes, directly to object storage
GET    /v1/photos/{id}        → { state: "ready", urls: { grid, feed, full }, … }
DELETE /v1/photos/{id}

PUT    /v1/photos/{id}/like            DELETE /v1/photos/{id}/like
POST   /v1/photos/{id}/comments        { text, client_id }
GET    /v1/photos/{id}/comments?order=top&cursor=…

POST   /v1/stories            like POST /v1/photos
GET    /v1/stories/tray       → [ { author, newest_item_id, seen }, … ]     the row of rings
GET    /v1/stories/{author}   → [ { item_id, url, ends_in_s }, … ]
POST   /v1/stories/seen       [ { author, item_id }, … ]                     in groups
GET    /v1/stories/items/{id}/viewers?cursor=…                              only for the author

GET    /v1/explore?cursor=…   → 24 × { photo_id, grid_url, w, h }
PUT    /v1/me/privacy         { private: true }
```

Three details:

- **The like is a `PUT`.** It sets a state ("Ana likes photo 7"). Repeating it after a timeout changes nothing ([lesson 10](../01-fundamentals/10_api_design.md)).
- **`client_id`** is chosen by the phone. A repeated `POST` with the same value returns the first photo instead of creating a second one.
- **IDs are text in JSON,** because they have 64 bits ([lesson 19](../01-fundamentals/19_unique_ids_and_clocks.md)).

## 4. Data model

| Data | Partition key, sort key | Content | Question it answers |
|---|---|---|---|
| `photos` | shard of `author_id`, `photo_id` descending | caption, state, size, `file_key`, `like_count`, `comment_count` | the profile grid; one photo by its ID |
| `likes` | `photo_id` + bucket, `user_id` | time | "insert once"; who liked this? |
| `comments` | `photo_id`, `comment_id` | author, text, state, parent | newest comments of a photo |
| `story_items` | `author_id`, `item_id` | `file_key`, `expires_at`, audience | the active items of one author |
| `story_views` | `item_id` + bucket, `viewer_id` | time; kept 48 hours | who has seen my story? |
| `story_seen` | `viewer_id` | map: author → last item seen | which rings are grey? |
| `tray` (cache) | `viewer_id` | author, newest item, closeness | the row of rings |
| `follows` | both directions, as in [case 04](04_news_feed.md) | accepted or requested | may this person see that account? |

**Which stores?** Every question is a key lookup or a short range under one key. `photos` needs transactions within one account (state, counters, privacy), so we take a sharded relational database; that is also what Instagram [started with](https://media.postgresql.org/sfpug/instagram_sfpug.pdf). `likes`, `story_views` and `story_seen` have many writes and simple questions: a partitioned key–value or wide-column store. The files live in object storage, and the rows only contain `file_key`, a random name.

**Why a random `file_key` and not the photo ID in the address?** IDs are ordered by time and can be guessed roughly. A random name of 128 bits can't be found by trying. It also lets us give a photo a *new* address without changing its ID. We need this in section 6.6.

## 5. High-level design

**Publishing**

```mermaid
flowchart TD
    P["Phone"] -->|"1 · create"| A["App servers"]
    P -->|"2 · bytes"| IN[("Upload bucket")]
    IN -->|"3 · file arrived"| Q["Queue"]
    Q --> W["Image workers"]
    W -->|"4 · three sizes"| M[("Media bucket")]
    W -->|"5 · ready"| D[("Photos and<br/>story items")]
    D -->|"change event"| E["Event log"]
    E --> F["Feed service<br/>case 04"]
    E --> T["Tray builder"]
    E --> X["Explore index"]
```

1. The app server checks the account, creates a row in the state `created`, and answers with a pre-signed address.
2. The phone sends the bytes directly to object storage.
3. Object storage reports the new file to a queue.
4. A worker checks the file, makes the sizes and stores them under `file_key`.
5. The worker sets the state to `ready`. Only now does an event tell the other services. Nobody can see a photo whose files don't exist yet.

**Viewing**

```mermaid
flowchart TD
    V["Phone"] -->|"feed, tray, explore"| A["App servers"]
    V -->|"pictures"| C["CDN<br/>checks the signature"]
    C -->|"5 % misses"| M[("Media bucket")]
    A --> F["Feed service,<br/>tray cache,<br/>explore lists"]
    A -->|"10 rows in one call"| H[("Photo cache")]
    H -. "miss" .-> D[("Photos")]
    A -->|"may this viewer<br/>see this author?"| G[("Follows<br/>and blocks")]
    A -->|"what did I like?"| L[("Recent likes")]
```

The app server collects IDs, loads the rows from the cache in one call, drops what the viewer may not see, and signs the picture addresses. It never touches a picture. 30,000 feed pages and 30,000 trays per second at peak need about 100 app servers at 600 requests per second each.

## 6. Deep dives

### 6.1 Uploads: hand out a permission, not a server

**The naive way.** The phone sends 2 MB to an app server, which passes it on. At 5 Mbit/s one upload takes 3.2 seconds, and 600 per second mean about 1,900 open uploads at any time, which carry bytes through servers that should answer feed requests.

**The pre-signed address.** The app server signs a short text: *method PUT, this key, this size, this checksum, valid for 15 minutes*. Everybody who has the address may do exactly this one thing. Object storage checks the signature by itself. (How the signature is calculated and checked: [case study 22](22_object_storage.md).)

```mermaid
sequenceDiagram
    participant P as Phone
    participant A as App server
    participant S as Object storage
    participant W as Image worker
    P->>P: shrink to 2 MB, calculate checksum
    P->>A: POST /v1/photos (caption, size, checksum)
    A->>A: row in state created, sign the address
    A-->>P: photo_id and upload_url
    P->>P: show the local picture in the feed
    P->>S: PUT bytes (signature, checksum)
    S-->>P: 200, stored
    S-)W: file arrived
    W->>W: check, remove GPS, make 3 sizes
    W->>S: write the sizes to the media bucket
    W->>A: state ready
    P->>A: GET /v1/photos/id
    A-->>P: ready, with final addresses
```

*Reading the diagram:* the phone talks to the app server only with small messages. The user sees the picture at once, because the phone shows its own file.

**What can go wrong with a signed address?** It is like a key: whoever holds it can use it. Amazon's documentation says that such an address can be used [several times until it expires](https://docs.aws.amazon.com/AmazonS3/latest/userguide/using-presigned-url.html), and that a second upload replaces the first. So somebody could upload a harmless picture, wait for the check, and then replace it. Our answers:

- **Two buckets.** Phones can write only to the upload bucket. The CDN reads only from the media bucket. The worker copies *the result of its own work* there. A later replacement is never delivered.
- **The server chooses the key,** and the size and checksum are part of the signature. Nobody can store 50 GB with a permission for 2 MB.
- **Never trust the file.** A file of 1 MB can unpack to a picture of 50,000 × 50,000 pixels and fill the worker's memory. Read the dimensions first, limit them, and run the decoder in a container without network access. Encode the pixels again instead of passing the original through. That also removes hidden data such as the GPS position of the home.

**Which sizes?** As in DP-02: 1,080 pixels wide (300 KB), feed (100 KB), grid (30 KB), all made at upload, because new photos are viewed within minutes. Rare formats are made at the first request and then stored. (Instagram's own photos are at most [1,080 pixels wide](https://help.instagram.com/1631821640426723), as its help pages say.)

**The ten seconds:** upload 3.2 s, waiting in the queue below 1 s, work about 1 s, event and fan-out 2 s. Some reserve is left for slow connections. Two tricks make it *feel* faster: start the upload while the user still writes the caption, and throw it away if they cancel. And send small pictures of the next screen early.

**Work that gets lost.** A queue can deliver twice: the file names follow from `file_key` and size, so a second run writes the same files again. An event can get lost: a job looks for rows that stay in `created` although their file exists, and queues them again. Files without a finished row are deleted after 24 hours.

### 6.2 Stories: forgetting on time

A story item must be invisible 24 hours after it was published. It sounds like "set an expiry time and let the database delete it". But look when things are *really* deleted:

| Layer | Automatic deletion | How late can it be? |
|---|---|---|
| row in a store with expiry (TTL) | in the background | DynamoDB: [within a few days](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/TTL.html) |
| file in object storage | lifecycle rule in whole days | S3 [rounds up to the next midnight UTC](https://docs.aws.amazon.com/AmazonS3/latest/userguide/intro-lifecycle-rules.html), so up to 48 hours after the upload for a rule of one day |
| copy in the CDN | when its cache time ends | up to the cache time |
| copy on a phone | when the app cleans up | unknown |

**Decision: expiry is a rule for reading, deletion is cleaning up.** The two are separated:

```mermaid
stateDiagram-v2
    [*] --> Processing: upload
    Processing --> Visible: sizes ready
    Processing --> Failed: broken file
    Visible --> Expired: 24 hours over, by the clock
    Visible --> Removed: author deletes
    Expired --> Archived: only the author can open it
    Archived --> Purged: author deletes the archive
    Expired --> Purged: account without archive
    Removed --> Purged: files and rows deleted
    Purged --> [*]
```

*Reading the diagram:* nobody *does* anything for the arrow from `Visible` to `Expired`. There is no job at this moment. Every reader compares `expires_at` with its clock. All other arrows are real work, and they may be late.

Three places enforce the 24 hours, so that one mistake isn't enough to break the promise:

1. **The tray** drops entries whose newest item is too old. It needs no lookup: the item ID contains its creation time ([lesson 19](../01-fundamentals/19_unique_ids_and_clocks.md)).
2. **The item list** returns only items with `expires_at > now`.
3. **The picture address** is signed, and the signature ends at `min(now + 1 hour, expires_at)`. Who saved the address gets an error from the CDN afterwards.

The server clocks may differ by some milliseconds, and the target is one minute. Fine. The phone's clock may be wrong by hours, so the phone gets "ends in 5,400 seconds" and not a time of day.

After that the cleaning runs without hurry: a lifecycle rule deletes the public sizes, a TTL removes the rows, and one picture is moved to a private, cheap storage class for the archive. If a cleaning job stands still for a day, we pay for 15 TB more, and nobody sees anything wrong.

**The row of rings (tray).** Who of my 200 followed accounts has an active story?

- *Pull:* 30,000 app starts × 200 accounts = 6 million lookups per second at peak.
- *Push:* 1,500 new items × 200 followers = 300,000 small writes per second at peak.

These are the same numbers and the same decision as for the feed, so we reuse its machinery: push to active followers, pull for stars. An entry is small: author (8 bytes), newest item (8), closeness (4). With 60 entries per viewer that is 1.2 KB, and 120 GB for 100 million viewers. A new item of the same author *replaces* the entry. Nothing has to be removed when a story ends, because step 1 above ignores old entries.

**The order of the rings.** Unseen ones first. Among these, the accounts that matter most to this viewer. Instagram's [explanation of 2023](https://about.instagram.com/blog/announcements/instagram-ranking-explained) names three signals: how often you view the stories of this account, how often you react to them, and how close your relationship seems. We calculate one number per pair (viewer, author) every night and add the age of the story when the tray is read. That is 60 multiplications, so no model server is needed. One detail matters for the feeling: **fix the order for the session.** If the rings move while the user taps, they open the wrong story.

**Seen or not seen, for the viewer.** The simple way stores a row for each item that somebody has seen: 6 billion rows per day, and a tray would have to read hundreds of them. But stories of one author are played in order. So it is enough to keep **one number per author: the last item seen.** The ring is coloured if `newest_item_id > last_seen[author]`. For 200 authors that is 200 × 16 bytes = 3.2 KB per viewer, in one value, read with one lookup. The app sends progress in groups of about ten, so 180,000 views per second become 18,000 writes per second. If the last group is lost, the viewer sees two pictures again. Nobody minds.

**Seen by, for the author.** The author wants names. This needs one row per item and viewer: 6 billion per day × 40 bytes = 240 GB per day, kept for 48 hours, about 500 GB. For a normal story that is one small partition. For a star with 15 million viewers, one partition would get all the writes and grow to 600 MB, so the key contains a **bucket**: `item_id` plus `hash(viewer_id) mod 64`. Nobody reads 15 million names. We show the number, which comes from a counter as in section 6.3, and the first few hundred names, sorted by closeness.

### 6.3 Likes and comments when a star posts

DP-02 worked out the basic idea: the **fact** ("Ana likes photo 7") is one exact row, and the **number** is derived from the facts, once per second. So the hot counter gets one update per second, whatever happens. Here we look at the two places that still hurt.

**First place: the partition with the facts.** The star's photo gets 2 million likes in 10 minutes, 3,300 per second on average. Interest is highest at the start; assume five times as much in the first minute: **16,700 per second for one photo**. A partitioned store spreads different keys, but all these rows have the *same* partition key. As an example of a limit: one partition in DynamoDB accepts [1,000 write units per second](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/bp-partition-key-design.html).

*Solution:* add a bucket to the key, `(photo_id, hash(user_id) mod 64)`. 16,700 ÷ 64 = 260 writes per second in each bucket. The rule "once per user" still holds, because the same user always lands in the same bucket. The price: "who liked this?" must read 64 places, but the app shows only a few names first, preferably friends.

*The trap:* how many buckets does a photo have? One for everybody would be too few, 64 for everybody would be 64 reads for a photo with three likes. So the number is stored in the photo row when the photo is created: 64 for accounts with more than a million followers, otherwise 1. What if an unknown person's photo suddenly becomes famous? Then the number is raised from 1 to 64, and for this photo a like checks *two* places: the old bucket and the new one. If you forget the old one, people can like twice.

**Second place: the reads.** Millions of people load the same photo row. It lies in the memory of every app server for one or two seconds, so the shared cache gets at most about 100 requests per second for it. When the entry ends, one request reloads it and the others wait for it ([caching, section 6](../01-fundamentals/04_caching.md)).

```mermaid
flowchart TD
    U["Like from Ana"] --> S["Like service"]
    S -->|"insert if new<br/>photo 7, bucket 41, Ana"| L[("Likes")]
    S -->|"add photo 7"| R[("Ana's recent likes")]
    L -->|"only real changes:<br/>+1 or −1"| E["Event log<br/>by photo ID"]
    E --> C["Counter job<br/>sums one second"]
    C -->|"one update:<br/>+16,700 and log position"| P[("Photo row")]
    P --> H["Cache, then<br/>memory of the app servers"]
    N["Nightly recount"] -. "compares and repairs" .-> P
```

*Reading the diagram:* a repeated like stops at the first store, because "insert if new" reports that nothing changed. So no event is written, and the sum stays right. The counter job stores its position in the log in the same transaction as the new number. After a crash it continues exactly there.

**What does "honest" mean for a counter?**

- *My own like is always included.* The app knows that I liked the photo (`liked_by_me`, from `recent_likes`). If the number is too old to contain it, the app adds 1. "0 likes" below my red heart would look broken.
- *It never counts twice, and it can go down.* If a clean-up removes 40,000 fake accounts, their likes are removed as facts. 40,000 events of −1 follow, and the number is right again. Without the facts, nobody could repair it.
- *Large numbers are rounded for display.* "2.0 million" hides that the number is two seconds old. The exact number remains available for the author.
- *The author can switch the number off.* Instagram [offers this since May 2021](https://about.instagram.com/blog/announcements/giving-people-more-control). It is a rule for the display. The counting continues.

**Comments** are 20 times rarer than likes, but they carry text. [Case study 07, section 6.7](07_video_streaming_platform.md) designs two levels, two orders, and a spam check before others see a comment. What is different here:

- The feed shows two comments under each photo. They must come with the feed page, so the photo row in the cache contains them as a small copy (about 200 bytes). A job updates it when the order of the top comments changes.
- Blocked users: if Ben has blocked Carl, Ben must not see Carl's comment under *anybody's* photo. So comments are filtered for each viewer with the list of blocks, and the copy in the cache contains four comments, so that two remain.
- Under the star's photo arrive perhaps 300 comments per second. Nobody can read them. Everybody gets the same list of top comments from the cache, recalculated every few seconds, and "newest" shows a sample. Only the writers see their own comment at once.

### 6.4 The explore page: a funnel, mostly prepared

Explore shows photos of accounts that you *don't* follow. So there is no list to start from. The candidates are all public photos: 20 million new ones per day, and with 60 % public and a window of 30 days, **360 million**. No model can score them all in 300 ms.

[Case study 13](13_ml_system_recommendations.md) explains the funnel and the training. Instagram's engineers described their version in [2023](https://engineering.fb.com/2023/08/09/ml-applications/scaling-instagram-explore-recommendations-system/): several sources select candidates from billions, a light **two-tower model** reduces thousands of candidates, a heavy model scores the best 100, and a last step removes unsuitable content and avoids several posts of one author in a row. A part of the work is done in advance, outside the peak hours.

Our design for 3,000 pages per second at peak:

| Step | When | Cost |
|---|---|---|
| vectors of all photos (128 numbers, 1 byte each) | once, minutes after the upload | 360 M × 128 bytes = 46 GB, fits into the memory of a few index nodes |
| 500 candidates per active user | every few hours, and after strong signals ("liked three photos of climbing") | 100 M × 500 × 8 bytes = 400 GB |
| fresh candidates from the last likes | at the request, 30 ms | one search for similar vectors |
| scoring the best 100 | at the request, 80 ms | one batch in a model server |
| rules: variety, already seen, allowed? | at the request, 20 ms | see below |

**"Already seen"** needs memory. The last 1,000 photo IDs per user would be 8 KB each, 800 GB for all. A **Bloom filter** with 10 bits per entry needs 1.25 KB, 125 GB for all. It sometimes says "seen" for a new photo (about 1 %), and here that is harmless: there are enough others. (The structure is explained in [DSA lesson 41 — Probabilistic data structures](../../08-dsa/41_probabilistic_data_structures.ipynb).)

**The privacy check comes last and always.** The list is hours old. Meanwhile an author may have become private, deleted the photo or blocked the viewer. So each of the 24 photos is checked against the current state when the page is sent, as in case 04. If the model service is down, we show the prepared candidates in their stored order. The page gets a bit worse, not empty.

### 6.5 IDs that know their shard

A like arrives with only a photo ID. In which of our shards is the row? Photos are partitioned by *author*, so that a profile is one short read, and the like doesn't contain the author.

*Option 1:* a directory "photo → shard". One more lookup for each request, 60,000 per second only for likes, and 7.3 billion new entries per year. *Option 2:* ask all shards. No. *Option 3:* **put the shard into the ID.** Instagram described this in [2012](https://media.postgresql.org/sfpug/instagram_sfpug.pdf): 41 bits of time, **13 bits for the shard**, 10 bits of sequence.

```text
photo_id  264,845,132,813,104,205
time      photo_id >> 23            = 31,572,000,123 ms after our epoch → 1 January 2027, 10:00:00.123
shard     (photo_id >> 10) & 8191   = 5,181
sequence  photo_id & 1023           = 77
```

**What just happened:** two operations on a number replace a lookup in a directory. The ID also sorts by time, so `ORDER BY photo_id DESC` gives the newest photos.

13 bits are 8,192 **logical shards**, which are not machines. After five years the photo rows have 36.5 TB, so 4.5 GB per logical shard. We start with 32 machines, 256 logical shards on each, about 1.1 TB per machine after five years. A small table maps shard to machine. If a machine becomes full, we copy half of its logical shards to a new one and change the table. No ID changes, and no row needs a new shard number. (The general rule is "many more partitions than nodes", [lesson 07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md).)

*The price:* an account can never leave its logical shard, because its photo IDs contain the number. If one shard holds three stars, we can give this logical shard a machine of its own, but not split it. And 13 bits are fixed for ever. So choose more than you think you need.

### 6.6 Private accounts and a CDN that knows nobody

The app server checks every *request for data*. But the picture itself comes from a CDN server in Jakarta, which has never heard of followers. If Ana's private photo has the address `cdn.example/p/9f3c…/1080.jpg`, and Ben sends this address to Carl, then Carl sees the picture.

| Option | Who can open it | Cost |
|---|---|---|
| long random address, no check | everybody who gets the address, for ever | none |
| the CDN asks our servers for each picture | exactly the allowed persons, at once | 480,000 checks per second at peak, and our servers are needed for each picture |
| **signed address that ends** | everybody who gets the address, for up to an hour | one calculation per address |

**Decision:** random address for public photos, signed address for private photos and all stories. The signature covers the path and the end time, and the CDN verifies it without asking us. An HMAC signature takes about a microsecond, so even signing all 300,000 addresses per second at peak would keep less than one processor core busy. [Lesson 05](../01-fundamentals/05_cdn_and_edge.md) shows the code. Three details make it work in practice:

1. **The signature is not part of the cache key.** The CDN checks first, then looks up the picture by its path. Otherwise each follower would have a separate copy, and the hit ratio would be near zero.
2. **Round the end time.** If each request created a new end time, each address would be new, and the phone would load the same picture again and again. So we round up to the next full hour plus one: all requests within an hour get the same address, and it is valid for 1 to 2 hours. To keep the promise "within an hour", use steps of 30 minutes: valid for 30 to 60 minutes.
3. **Nobody can go around the CDN.** The media bucket accepts only requests of the CDN.

**When the state changes**

- *Ben is removed as a follower.* All requests for data refuse him at once. Addresses that he already has end within an hour. New ones he doesn't get.
- *A public account becomes private.* This is the difficult case. The old addresses have no signature and may be stored in the CDN for a year. So each photo gets a **new `file_key`**: a job copies the files inside object storage, updates the rows, deletes the old files and purges them from the CDN. 500 photos with four files each are 2,000 copies, done in a minute or two. Feeds and profile are closed at once, before the job starts.
- *A private account becomes public.* Nothing to do for old photos: their signed addresses continue to work. New photos get plain ones.

**Be honest about the limit.** Who can see a picture can photograph the screen. The system can promise "strangers can't open it", not "no follower will pass it on". Say this in an interview. It shows that you know what the technique protects.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the system does |
|---|---|---|---|
| Image workers too slow | new photos stay "processing" | age of the oldest job above 10 s | add workers; stories first, because their time is running |
| One broken file crashes a worker again and again | one failed upload | number of attempts per job | after 3 attempts into a separate queue, state `failed` |
| The expiry check is forgotten in a new client version | nothing wrong | an artificial user opens a story after 24 h 2 min | the signed address has ended, so the CDN refuses |
| Counter job stands still | old numbers, own likes still right | age of its log position | continues from its position; nothing is lost |
| One partition of `likes` is hot | likes of one photo are slow | latency per partition | raise its number of buckets, check both places |
| CDN provider has an outage | grey boxes instead of pictures | error rate measured on the phones | the app server writes addresses of a second provider |
| `follows` can't be reached | private content missing | error rate | **fail closed**: show public content, hide private |
| Signing key stolen | nothing | hard to notice | two keys are valid at the same time, so that one can be replaced within an hour |

**Watch:** the time from "upload confirmed" to "visible for followers" (p95 and p99), the hit ratio of the CDN per picture size, the share of addresses that are refused (a jump means wrong clocks or a wrong key), the difference found by the nightly recount, and the age of the oldest story file that should be gone.

**Test the promises all the time.** A robot account publishes a story, and another one tries to open it after 24 hours and 2 minutes. A third one is removed as a follower and tries its old addresses an hour later. These tests are cheap, and each one guards a promise that users care about.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| upload with a pre-signed address | through the app servers | app servers stay small, big peaks don't matter | tiny files, or the content must be checked before it is stored |
| expiry checked on reading | a job that deletes at the right second | exact, and a late job does no harm | never for visibility |
| last item seen per author | a row per item and viewer | 3 KB per viewer, one lookup | items can be opened in any order |
| tray by push, stars by pull | only pull | 20 times fewer operations | few users, or followed lists are very short |
| buckets for likes of large accounts | buckets for all photos | no 64 reads for small photos | the store splits hot keys by itself |
| counter once per second | exact counter in the request | no hot row | small app: below some 100 likes per second and photo |
| explore lists prepared | everything at the request | cheaper at peak, a fallback exists | the interests of a user change within minutes (short videos) |
| shard number in the ID | directory | no lookup, nothing that can fail | accounts must move between shards |
| signature that ends | a check for each picture | 480,000 fewer requests per second | material where one hour is too long, e.g. medical images |

## Visualize it

One second at peak, with the load on each arrow. Use it to check whether you can explain every number:

```mermaid
flowchart TD
    U["Users"] -->|"600 photos +<br/>1,500 story items"| S[("Object storage")]
    U -->|"300,000 feed and<br/>180,000 story pictures"| CDN["CDN<br/>672 Gbit/s"]
    CDN -->|"24,000 misses<br/>34 Gbit/s"| S
    U -->|"63,000 pages: feed, tray, explore<br/>60,000 likes<br/>18,000 groups of seen"| A["App servers"]
    A -->|"60,000 inserts"| L[("Likes")]
    A -->|"18,000 writes"| V[("Seen")]
    L -->|"one update per<br/>photo and second"| P[("Photos")]
    A -->|"300,000 rows,<br/>mostly from the cache"| P
```

*Reading the diagram:* the upper half moves bytes and needs almost no logic. The lower half moves small records and needs all the logic. The two halves meet only in the addresses that the app servers sign. If an interviewer asks what you would build first, the answer is this separation. Everything else can grow later.

## Common mistakes

- **Designing the feed again.** It is a good topic, but it is case 04. → "I take the feed as given and go deep on photos, stories and counters. Is that what you want to hear?"
- **Sending pictures through the app servers.** → Pre-signed addresses for the upload, CDN for the download.
- **Trusting the uploaded file.** → Two buckets, limits, new encoding, no GPS data.
- **Relying on a TTL for the 24 hours.** It deletes hours or days later. → Check the time when reading, and let the signature end.
- **One row per story view to colour the ring.** → One number per author.
- **A counter that is increased in the request.** One star blocks one row. → Facts first, then a sum per second.
- **Changing the number of buckets without checking the old one.** Users can like twice. → Keep the old bucket for the check.
- **"Private accounts are checked in the API", and nothing about the pictures.** → Signed addresses, and say what happens when a state changes.

## Interview corner

**Q1. A star with 50 million followers publishes a story. What happens in the next ten minutes?**

<details><summary>Answer</summary>

One item is uploaded and processed like any other. We don't push it to 50 million trays; the star is in the "pull" group, so each viewer's tray request adds the star's newest item from a small list in memory. The picture is loaded by millions, but it is one file, so the CDN serves it. I would fill the CDN's regional caches before the item becomes visible. The writes are harder: "seen by" rows for one item, perhaps 15 million. They go into 64 buckets, and the app sends them in groups. The number for the author is summed up once per second.
</details>

**Q2. How do you make sure that nobody sees a story after 24 hours?**

<details><summary>Answer</summary>

I don't rely on deletion, because databases and object storage delete with a delay of hours or days. Visibility is a comparison on reading: the tray, the list of items and the signature of the picture address all end at the same time. Any one of them would be enough for a normal user, and the signature also stops somebody who saved the address. Files and rows are removed later by slow jobs. A phone that has already loaded the picture can hide it, but I can't force a changed app to do so.
</details>

**Q3. The like count under a photo shows 0, although I have just liked it. Is this a bug?**

<details><summary>Answer</summary>

In the data it is not: the number is a sum that is up to some seconds old. For the user it is a bug. So the answer of the API contains `liked_by_me`, which comes from my own list and is always current, and the app shows at least 1 when it is true. This is "read your own writes" for one user, without making the counter exact for everybody.
</details>

**Q4. Why not store the pictures in the database?**

<details><summary>Answer</summary>

17.7 PB per year would make the database enormous, and every backup, copy and cache would be full of bytes that never change. Object storage is several times cheaper per byte, can be read by a CDN directly and scales without my help. What I lose is one transaction for row and file. I replace it by an order: first the file, then the row becomes `ready`. A file without a row is garbage that a job removes. A row without a file never becomes visible.
</details>

**Q5. Traffic is fine, but the bill of the CDN is too high. What do you do?**

<details><summary>Answer</summary>

I look at bytes per view first. Stories are 432 of 672 Gbit/s, so their size matters most. A newer image format can save a good part at the same quality for phones that support it. Smaller pictures for small screens help too. Next: pictures that are loaded but never seen, because the app loads too far ahead. Two stories ahead are enough. Then the hit ratio, for example signatures that got into the cache key by mistake. Only after that do I negotiate prices or use a second provider.
</details>

**Q6. What changes if you open a second region in Europe?**

<details><summary>Answer</summary>

Pictures already come from nearby CDN servers, so the gain is in the data requests. Each account gets a home region where its rows are written. Posts and counters are copied to the other region with a delay of about a second, which our 10 seconds for likes allow. A like for an American photo from Europe is written in Europe and sent as an event to the home region of the photo. Blocks and the switch to "private" must arrive quickly, so I send them with priority and check them on reading. [Lesson 20 — Systems in several regions](../01-fundamentals/20_multi_region_systems.md) — goes through this step by step.
</details>

## Exercises

### Exercise 1 — highlights (easy)

Authors want to keep selected stories on their profile for longer than 24 hours ("highlights"). What changes in the data, in the files and in the expiry rules?

<details><summary>Solution</summary>

A highlight is a *list of references* to archived items: `highlights(author_id, highlight_id)` with a title and item IDs. The item stays expired as a story: it doesn't return to the tray. The file is moved from the archive back to the media bucket under a **new** `file_key` with the normal sizes, because the old public files have been deleted. Its address is signed as usual, without the limit of `expires_at`. Deleting a highlight removes the reference and the copied files, not the archive. The trap is to extend `expires_at` of the original item: then it would appear in all trays again.
</details>

### Exercise 2 — a fourth state for stories (medium)

"Close friends": a story is visible only to people on a list that the author keeps. Where is this checked, and what may a person who is not on the list notice?

<details><summary>Solution</summary>

Nothing, that is the requirement: no ring, no hint, no different number.

- **Fan-out:** push the entry only to the members of the list. It is short, so push is cheap even for a star.
- **Stars by pull:** the star's small list contains the audience of each item. The tray request checks the membership of the viewer, and takes the newest item that this viewer *may* see.
- **Item list:** filter by audience again, because the list of friends can have changed since the fan-out.
- **Address:** signed, as for all stories.

A frequent leak: `newest_item_id` in the tray of a person who isn't on the list. The ring would be coloured, and behind it there would be nothing.
</details>

### Exercise 3 — the recount finds a difference (medium)

The nightly job finds that 0.02 % of the photos have a wrong `like_count`, always too high by 1 to 3. Name two possible causes, and how you would find the right one.

<details><summary>Solution</summary>

Too high, never too low, points to events that were counted twice or removals that were not counted.

1. **The counter job writes the number and its log position separately.** After a crash between the two it repeats a second. Check: do the affected photos have likes in the second before a restart of the job?
2. **Removals without an event.** When an account is deleted, a clean-up job deletes its likes directly in the store, without −1 events. Check: do the differences match likes of deleted accounts?
3. **A like checked only the new bucket** after the number of buckets was raised, so a few users exist twice. Check: group the facts by user and look for 2.

In all cases repair the cause first, then write the recounted numbers. During the repair, the job must not overwrite likes that arrived after its count: it should write the *difference* as an event.
</details>

### Exercise 4 — cheaper story views (medium)

Product says: authors with more than 10,000 viewers never open the list of names. How much can you save, and what do you have to keep?

<details><summary>Solution</summary>

Assume that such stories get 40 % of all views. Then 40 % of 240 GB per day, about 96 GB, needn't be written as rows, and the hottest partitions disappear completely.

You still need the **number of different viewers**. Counting views isn't the same, because many watch twice. Exact counting needs the set of viewers, which is what we wanted to avoid. A HyperLogLog estimates it with about 1 % error in 12 KB per item, and partial results from several servers can be merged. Keep the names of viewers with high closeness (friends of the star) as a short list, because these are the names that the author looks for. And say the rule in the product: "names are shown up to 10,000 viewers".
</details>

### Exercise 5 — collaborative posts (hard)

Two authors publish one photo together. It appears on both profiles and has *one* list of likes. One author is private, the other public. Design it with our partitioned data.

<details><summary>Solution</summary>

- **One home.** The photo row lives in the shard of the author who creates it; the ID contains this shard. Likes and comments use the photo ID, so they are shared automatically.
- **The second profile** needs a reference in the shard of the second author: `profile_entries(author_id, photo_id, role)`. The profile grid reads photos and references and merges them by ID, which is the order of time.
- **Two shards can't be changed in one transaction.** The invitation has states: `invited → accepted`. Accepting writes the reference, and an event confirms it in the photo row. If the event is lost, a job repeats it. Writing the reference twice is harmless.
- **Visibility** must be one rule that everybody understands. Who may see the photo: followers of both, or everybody because one is public? The safe choice: a private author can't add their name to a public post without agreeing that *this* post is public. Then the photo follows the setting of its home author.
- **When something changes:** if the home author deletes the photo, the reference becomes a dead pointer that the grid filters. If the second author leaves, only the reference goes. If the home account is deleted, the photo goes too, or it must move to a new ID in the other shard. Decide it before the launch.
</details>

## Recap

- Separate bytes from records: pictures go from the phone to object storage and come back through the CDN. App servers only sign addresses.
- A pre-signed address is a key for one action. Use a second bucket, limits and a new encoding, because the file can't be trusted.
- Stories: **expiry is a check on reading, deletion is cleaning up later.** Tray, item list and signature end at the same time.
- The ring needs one number per author, the "seen by" list needs one row per viewer. Two questions, two data models.
- Likes are facts, the count is a sum. Buckets protect the partition of a star, one update per second protects the counter, and a recount repairs errors.
- Explore is a funnel: prepare candidates, score only the best 100 at the request, check permissions last.
- The shard number in the ID replaces a directory. Many logical shards on few machines make growth easy.
- Private pictures need signed addresses that end soon, and new file names when an account becomes private.

## Go deeper

- [Instagram's talk about PostgreSQL (2012, slides)](https://media.postgresql.org/sfpug/instagram_sfpug.pdf) — how a small team went from one database to thousands of logical shards. Funny and concrete.
- [Scaling the Instagram Explore recommendations system (Meta, 2023)](https://engineering.fb.com/2023/08/09/ml-applications/scaling-instagram-explore-recommendations-system/) — the real funnel behind section 6.4.
- [Instagram Ranking Explained (2023)](https://about.instagram.com/blog/announcements/instagram-ranking-explained) — the signals for feed, stories, explore and reels, from the head of Instagram.
- [Finding a Needle in Haystack: Facebook's Photo Storage (OSDI 2010)](https://www.usenix.org/conference/osdi10/finding-needle-haystack-facebooks-photo-storage) — what happens below the word "object storage" when there are billions of small files.
- [TAO: Facebook's Distributed Data Store for the Social Graph (2013)](https://www.usenix.org/conference/atc13/technical-sessions/presentation/bronson) — a store made for follows, likes and their counts.
- [AWS — Download and upload objects with presigned URLs](https://docs.aws.amazon.com/AmazonS3/latest/userguide/using-presigned-url.html) — the exact rules of such addresses, including who can misuse them.

**Next:** [lesson 16 — Live video: Zoom and Twitch](16_live_video_zoom_and_twitch.md).
