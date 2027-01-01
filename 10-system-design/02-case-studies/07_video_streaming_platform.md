# Video streaming platform — one upload, three hundred small jobs, half a million viewers

**10 · System design › Case studies · Lesson 07** · ~115 min · Level: Core · Prerequisites: [estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [CDN and edge](../01-fundamentals/05_cdn_and_edge.md), [message queues](../01-fundamentals/09_message_queues_and_streaming.md), [storage](../01-fundamentals/15_storage_and_data_platforms.md) · updated: 2027-01-01

> **Before you read:** set a timer to 45 minutes and design it yourself. The task in one sentence: *"Design a platform on which people upload videos and everybody else can watch them, on any device and any connection."*

## What you'll learn

- Accept large uploads over bad connections with a **resumable, chunked upload** that never touches your app servers.
- Turn one uploaded file into many versions with a **transcoding pipeline**, modelled as a graph of small, repeatable jobs.
- Explain **segments, manifests and adaptive bitrate playback**, and calculate when a player freezes.
- Choose a **CDN strategy**, and show why delivery costs more than everything else.
- Decide which videos deserve an expensive, better encoding.
- Count views at 54,000 events per second, and say what a "view" is.
- Describe what changes for **live** video.
- Extend the design to YouTube: **subscriptions, comments and Shorts**.

## Big picture

Think of a publisher who receives a handwritten manuscript. Nobody sells the manuscript itself. The publisher first makes a hardcover, a paperback, a large-print and a pocket edition, and then ships them to bookshops *before* readers ask. A reader takes the edition that fits. A video platform does the same: the uploaded file is the manuscript, **transcoding** (decoding a video and encoding it again in another size or format) makes the editions, and the CDN is the chain of bookshops.

What makes this system special:

| Property | Consequence for the design |
|---|---|
| Files are huge (hundreds of MB), metadata is tiny | bytes and metadata take completely different paths |
| One write causes minutes of computing | processing must be asynchronous, parallel and repeatable |
| Delivery is measured in terabits per second | the CDN *is* the product; your own servers never send video |
| Viewers notice a one-second freeze | quality adapts every few seconds, and the decision is made in the player |
| A few videos get most of the views | treat popular and forgotten videos differently |

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| Who uploads: a studio or everybody? | everybody; 200,000 videos per day, 6 minutes on average |
| How many viewers? | 10 million per day, 30 minutes each, worldwide |
| How soon must an upload be watchable? | a typical video within a few minutes after the upload ends |
| Live video? | not in the first version; describe what would change |
| Paid content with copy protection? | no; but videos can be private |

**Functional requirements**

1. Upload a video of up to 10 GB, and continue after a lost connection.
2. Watch it on phone, browser or TV, with quality that fits the connection; jump to any position.
3. Show title, owner and a view count.
4. Private and deleted videos can't be watched.

**Non-functional requirements**

- **Start-up:** the picture appears within 2 s for 95 % of plays.
- **Rebuffering** (freezing because the player has run out of data): less than 0.5 % of the watching time.
- **Durability:** once the upload is confirmed, the video is never lost.
- **Availability:** 99.99 % for playback, 99.9 % for uploads.
- **Freshness:** a view count may be a minute late.

The first two targets are not arbitrary. A study of 23 million views found that viewers start to give up after about 2 seconds, and that each additional second of delay raises the abandonment rate by 5.8 %. Viewers whose video froze for 1 % of its length or more watched about 5 % less ([Krishnan and Sitaraman, 2012](https://people.cs.umass.edu/~ramesh/Site/HOME_files/imc208-krishnan.pdf)).

**Out of scope:** recommendations, search, advertising, copyright detection. (Recommendations are [case 13](13_ml_system_recommendations.md).) Subscriptions, comments and Shorts come as an extension in section 6.7.

## 2. Estimates

We use 1 day ≈ 10⁵ s, peak = 3 × average, and decimal units.

Our quality ladder: each video is stored in five **renditions** (versions of the same video) of 0.3 (240p), 0.8 (360p), 1.4 (480p), 3 (720p) and 5 Mbit/s (1080p). Together they need 10.5 Mbit/s. Uploaded files have about 10 Mbit/s, and a viewer receives 3 Mbit/s on average.

| Quantity | Calculation | Result |
|---|---|---|
| people watching at once | 10 M × 1,800 s ÷ 10⁵ | 180,000 on average, **540,000 at peak** |
| traffic to viewers | 540,000 × 3 Mbit/s | **1.62 Tbit/s at peak** |
| volume delivered | 1.8 × 10¹⁰ s × 3 Mbit/s ÷ 8 | 6.75 PB per day, about **200 PB per month** |
| segment requests | 540,000 ÷ 6 s | **90,000/s at peak** |
| uploads | 200,000 ÷ 10⁵ | 2/s, 6/s at peak |
| size of one original | 360 s × 10 Mbit/s ÷ 8 | 450 MB; **90 TB per day**; 21.6 Gbit/s at peak |
| size of all renditions | 360 s × 10.5 Mbit/s ÷ 8 | 473 MB; **95 TB per day**, 34 PB per year |
| computing | 1.2 M video-minutes × 10 core-minutes | 7,200 CPU cores on average, **21,600 at peak** |
| video starts | 60 M per day (5 minutes each) | 600/s, 1,800/s at peak |
| metadata | 200,000 × 2 KB | 0.4 GB per day |

The "10 core-minutes per minute of video for the whole ladder" is an assumption for a common codec in software. Real values vary by a factor of ten in both directions, so measure yours.

**What the numbers decide**

- **Delivery dominates.** 200 PB per month at an assumed $0.02 per GB are **$4 million per month**. Storing one year of renditions at $0.02 per GB-month costs $0.7 million per month. So every bit saved in the *encoding* pays back in the *delivery*.
- **Uploads and playback never pass through app servers.** Six uploads per second sound harmless, but they are 21.6 Gbit/s.
- **Transcoding is a big, uneven batch load.** 21,600 cores are about 340 machines with 64 cores, at peak only. It calls for a queue and a worker fleet that grows and shrinks.
- **Metadata is small.** 1,800 starts per second and 146 GB per year fit on one relational database with replicas and a cache.

## 3. API

```text
POST /v1/videos                       { "title": "...", "size_bytes": 450000000, "sha256": "..." }
     → 201 { "video_id": "v_81f", "upload_id": "u_55", "part_size": 8000000 }

POST /v1/uploads/{upload_id}/urls     { "parts": [1, 2, 3, 4] }
     → 200 { "1": "https://bucket.example/...signature...", ... }     valid for 1 hour

PUT  <signed URL>                     bytes of the part, directly to object storage
     → 200 with an ETag (a fingerprint of this part)

GET  /v1/uploads/{upload_id}          → { "stored_parts": [1, 2, 4] }     after a lost connection
POST /v1/uploads/{upload_id}/complete { "parts": [ { "n": 1, "etag": "..." }, ... ] }
     → 202 { "status": "processing" }

GET  /v1/videos/{video_id}/play       → { "manifest_url": "...", "status": "ready" } + signed cookie
POST /v1/events                       a batch of player events (started, 10 s watched, froze, ended)
```

`complete` answers **202 Accepted**: "I have it, the result comes later." The client asks for the status, or receives a notification.

## 4. Data model

```mermaid
erDiagram
    VIDEOS ||--o{ RENDITIONS : "is encoded as"
    VIDEOS ||--o{ TASKS : "is processed by"
    VIDEOS ||--o| VIEW_COUNTS : "is counted in"
    VIDEOS {
        string video_id PK
        string owner_id
        string title
        string status
        string visibility
        int active_version
    }
    RENDITIONS {
        string video_id PK
        int version PK
        string name PK
        int bitrate_kbit
        string codec
    }
    TASKS {
        string video_id PK
        int version PK
        string task_key PK
        string state
        int attempts
    }
    VIEW_COUNTS {
        string video_id PK
        int views
    }
```

| Data | Store | Why | Alternative |
|---|---|---|---|
| videos, renditions, tasks | relational database | small, structured, status changes need transactions | a document store works too; no real gain at this size |
| originals and segments | object storage | petabytes of files that never change | a distributed file system: more operations for you |
| view counts | relational table fed by a stream, cached | few rows, many reads | see deep dive 6.4 |
| player events | a log, then columnar files | 1.8 billion per day, read in bulk | a database would drown in inserts |

Files get names that are never reused, such as `v_81f/2/720p/seg_00017.m4s` (video, version, rendition, segment). A new encoding is a new **version**. When it is complete, one update of `active_version` switches the viewers over. So a segment can be cached for a year, and nobody ever sees half of an old and half of a new encoding.

## 5. High-level design

The system has two halves that meet only in object storage. First the **write path**:

```mermaid
flowchart TD
    C["Uploader"] -->|"1 create, 4 complete"| V["Video service"]
    C -->|"2 parts, signed URLs"| O[("Object storage<br/>originals")]
    V --> DB[("Metadata<br/>database")]
    V -->|"5 upload finished"| Q["Pipeline scheduler"]
    Q --> T["Task queues<br/>one per priority"]
    T --> W["Transcoding workers<br/>grow and shrink"]
    O -->|"read"| W
    W -->|"6 segments, manifests"| S[("Object storage<br/>segments")]
    W -->|"7 task done"| Q
    Q -->|"8 set ready"| DB
```

1. The client creates a video. The service writes a row with status `uploading` and starts a multipart upload.
2. The client uploads parts directly to object storage with signed URLs, several in parallel.
3. After a lost connection it asks which parts are stored, and sends only the missing ones.
4. `complete` makes the storage join the parts. The service checks size and checksum and sets the status to `processing`.
5. The scheduler receives the event and creates the graph of tasks (deep dive 6.2). The event is published through an **outbox** ([lesson 09](../01-fundamentals/09_message_queues_and_streaming.md)), so a crash can't lose it.
6. Workers read the original, and write segments and manifests.
7. Each worker reports its finished task. When all required tasks are done, the scheduler sets the video to `ready` (arrow 8).

The **read path** touches our servers once per video, not once per segment:

```mermaid
flowchart TD
    P["Player"] <-->|"1 play request<br/>2 manifest URL, cookie"| A["Playback service"]
    A --> R[("Cache and<br/>metadata replicas")]
    P -->|"3 manifest, 4 segments"| E["CDN edge"]
    E -->|"miss"| H["Origin shield"]
    H -->|"miss"| S[("Object storage<br/>segments")]
    P -->|"5 player events"| K["Event log"]
    K --> G["Counting job"]
    G --> R
```

The playback service checks once whether this viewer may watch the video, and returns the manifest address and a signed cookie. From then on the player talks to the CDN only. Even if our whole backend fails, everyone who is already watching can watch to the end (as long as the cookie is valid).

## 6. Deep dives

### 6.1 Uploads that survive a tunnel

A phone uploads 450 MB with 10 Mbit/s. That takes 6 minutes. If the connection breaks after 80 % and the upload has to start again, 4.8 minutes are wasted, and on a train it may never finish.

| Option | Good | Bad |
|---|---|---|
| one `POST` through our app servers | simple | every retry starts at zero; servers are blocked for minutes; we pay for the bytes twice |
| parts through our upload servers | we can inspect the data at once and start processing early | 21.6 Gbit/s through machines that we operate |
| **parts directly to object storage, signed URLs** | nearly no load on us; parts in parallel; durable at once | we see the content only afterwards |

*Decision:* the third. With 8 MB parts, the file has 57 parts, and a lost connection costs at most the parts in flight (6.4 s of work each at full speed). Object stores offer this as **multipart upload**. S3, for example, allows up to 10,000 parts of 5 MiB to 5 GiB ([limits](https://docs.aws.amazon.com/AmazonS3/latest/userguide/qfacts.html), December 2026). A 10 GB file in 8 MB parts has 1,250 parts, so we are far from the limit.

Four details that show experience:

- **Repeating a part is harmless.** Part 12 sent twice simply replaces itself. That is why a retry needs no special logic.
- **Checksums per part and for the whole file** find data that was damaged on the way.
- **Forgotten uploads cost money.** Delete the parts of uploads that were not completed within, say, 7 days. A storage lifecycle rule does it.
- **Don't trust the file.** The worker that opens it first runs isolated, with limits for time and memory: video decoders have a long history of security holes.

If time to publish matters more than simplicity, process *while* uploading. Facebook described such a system in 2017: clients cut the video at suitable places, and encoding starts when the first piece arrives. Together with parallel processing this cut the time from "upload finished" to "can be shared" by a factor of 2.3 to 9.3 ([SVE paper](https://www.cs.princeton.edu/~wlloyd/papers/sve-sosp17.pdf)). We would switch to it for a messenger or a news app.

(There is also a protocol that isn't tied to one storage vendor: [tus](https://tus.io/protocols/resumable-upload). The IETF is working on a [standard for resumable uploads](https://datatracker.ietf.org/doc/draft-ietf-httpbis-resumable-upload/); as of December 2026 it is still a draft.)

### 6.2 The transcoding pipeline is a graph

A 10-minute video needs about 100 core-minutes of work. On one machine with 8 cores, that is 12.5 minutes, and a crash in minute 12 throws everything away. So we cut the work into pieces.

Where can we cut? A video codec stores a full picture only now and then (a **keyframe**), and otherwise just the changes to neighbouring pictures. The pictures from one keyframe up to the next are a **group of pictures (GOP)**. If no picture refers to anything outside of its group (a *closed* GOP), each group can be decoded and encoded without the others. So we cut only at keyframes, into **chunks** of about 10 seconds.

```mermaid
flowchart TD
    I["Inspect<br/>format, length, malware"] --> X["Split into chunks<br/>at keyframes"]
    I --> AU["Encode audio"]
    I --> TH["Make thumbnails"]
    X --> E1["Chunk 1<br/>five renditions"]
    X --> E2["Chunk 2<br/>five renditions"]
    X --> EN["Chunk n<br/>five renditions"]
    E1 --> J["Check, write<br/>segments and manifests"]
    E2 --> J
    EN --> J
    AU --> J
    J --> PU["Publish<br/>set active version"]
    TH --> PU
```

This is a **directed acyclic graph (DAG)**: tasks are the nodes, an arrow means "needs the result of", and there are no circles. A task may start when all its predecessors are finished. (Computing such an order is [topological sorting](../../08-dsa/15_topological_sort_and_union_find.ipynb).)

**The arithmetic:** 10 minutes are 60 chunks. With five renditions each, that makes 300 encoding tasks of 20 core-seconds on average. With 100 free cores, the 100 core-minutes take roughly **one minute** instead of 12.5. A crash now costs one task.

Why a DAG with a scheduler, and not one long script or one queue?

- **One script** can't run steps in parallel and repeats everything after an error.
- **A simple queue** has no notion of "when *all* 300 are done". Somebody has to count, and that somebody is the scheduler. ([Case 12](12_distributed_job_scheduler.md) builds one.)
- New steps (subtitles, a content check) are new nodes. Facebook's DAG had 153 tasks per uploaded video on average, according to the paper above.

Rules that make it robust:

1. **Tasks are idempotent.** The output name depends only on video, version, rendition and chunk. If a task runs twice, it writes the same file twice.
2. **A worker holds a task for a limited time** (a lease) and extends it while it works. If the worker dies, the lease runs out and another worker takes over. That is why cheap machines that the cloud provider may take back at any moment are fine here.
3. **At most 3 attempts, then a dead-letter queue.** A damaged file fails on every machine. It must not block the others, and the uploader gets an understandable message.
4. **Priorities, not one long line.** One queue for small renditions of new videos, one for the rest, one for re-encoding the archive. Set the video to `ready` when 360p and 480p exist, and add higher qualities later. A two-hour film then can't delay a thousand short clips.

### 6.3 Segments, manifests and the player

Playback is ordinary HTTP. Each rendition is cut into **segments** of a few seconds. A **manifest** (called *playlist* in HLS) lists the renditions, and for each rendition the segments:

```text
#EXTM3U                                                       master playlist (shortened)
#EXT-X-STREAM-INF:BANDWIDTH=900000,RESOLUTION=640x360
360p/index.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=3300000,RESOLUTION=1280x720
720p/index.m3u8

#EXTM3U                                                       720p/index.m3u8
#EXT-X-TARGETDURATION:6
#EXTINF:6.000,
seg_00001.m4s
#EXTINF:6.000,
seg_00002.m4s
#EXT-X-ENDLIST
```

(`BANDWIDTH` is the *peak* rate, so it is a little higher than the average.) Two formats dominate: **HLS** ([RFC 8216](https://www.rfc-editor.org/rfc/rfc8216.html)) and **MPEG-DASH**, an ISO standard. With segments in the shared CMAF format, one set of video files serves both, and only the small manifests exist twice. Without it, we would store 34 PB per year two times.

Two conditions make switching invisible: segment 17 covers **exactly the same time** in every rendition, and every segment **starts with a keyframe**, so the player can begin with any segment of any rendition. This is why keyframes must be placed at fixed intervals during encoding, and not where the encoder likes them best.

**How long should a segment be?** Short segments allow quick reactions and a quick start. But they need more requests, and more keyframes, which are the most expensive pictures. Apple's guide for its devices recommends 6 seconds, with a keyframe every 2 seconds ([authoring specification](https://developer.apple.com/documentation/http-live-streaming/hls-authoring-specification-for-apple-devices)). We follow it.

**Which rendition comes next?** The server doesn't decide; the player does, before each segment. This is **adaptive bitrate (ABR)**. Watch what happens if it does *not* adapt. The player has 20 s of video in its buffer and plays the 5 Mbit/s rendition, when the connection drops to 2 Mbit/s:

| Segment | stay at 5 Mbit/s: download | buffer afterwards | switch to 1.4 Mbit/s: download | buffer afterwards |
|---|---|---|---|---|
| 1 | 15 s | 11 s | 4.2 s | 21.8 s |
| 2 | 15 s | **freezes for 4 s**, then 6 s | 4.2 s | 23.6 s |
| 3 | 15 s | **freezes for 9 s**, then 6 s | 4.2 s | 25.4 s |

A 6-second segment at 5 Mbit/s has 30 Mbit, so it needs 15 s at 2 Mbit/s. During that time the player consumes 15 s and gains only 6 s: the buffer loses 9 s per segment. At 1.4 Mbit/s, it *gains* 1.8 s per segment.

Two ways to decide, usually combined:

- **By throughput:** estimate the speed from the last downloads and take the highest rendition safely below it. Good at the start. Bad when the estimate jumps around.
- **By buffer level:** nearly empty means lowest quality, nearly full means highest. In an experiment with more than half a million Netflix users, this idea reduced rebuffering by 10–20 % compared with the algorithm in use at that time ([Huang et al., 2014](https://yuba.stanford.edu/~nickm/papers/sigcomm2014-video.pdf)).

*Decision:* throughput while the buffer is filling, buffer level afterwards, and never more than one step up at a time.

**Start-up time.** Before the first picture come one play request, one or two manifests and the first segment. With the 0.8 Mbit/s rendition, a 6 s segment has 0.6 MB and takes 0.5 s at 10 Mbit/s; the 5 Mbit/s rendition would need 3 s. So start low and climb. Further tricks: 2-second segments at the very beginning, manifests that are already in the edge cache, and loading the first segment of the video the user will probably click next.

### 6.4 Which videos deserve more work?

Newer codecs need fewer bytes for the same quality, but far more computing. Suppose a new codec saves 30 % of the bytes and costs 100 core-minutes per minute of video. At $0.03 per core-hour:

```text
extra cost per video-minute     100 × $0.03 / 60                     = $0.05
saving per minute watched       30 % × 22.5 MB × $0.02 per GB        = $0.000135
break-even                      0.05 / 0.000135                      ≈ 370 views
```

So the new codec pays off from about **370 complete views**. Most uploads never get there. The logical policy:

| Videos | Encoding | Storage |
|---|---|---|
| new, unknown | basic ladder, one widely supported codec | standard |
| more than about 400 views, or growing fast | re-encode with the new codec; keep the basic ladder for old devices | standard, warm at the edges |
| not watched for a year | keep two renditions and the original | cheaper classes |

YouTube's engineers describe the same three groups: a few very popular videos that earn extra computing, a middle group, and a long tail that should cost as little as possible, plus old videos that suddenly become popular and must be encoded again ([Ranganathan et al., 2021](https://research.google/pubs/warehouse-scale-video-acceleration-co-design-and-deployment-in-the-wild/)). At their scale they even built their own chips for it.

**The CDN.** Segments are ideal for a CDN: fixed names, never changed. The question is how content gets to the edge ([lesson 05](../01-fundamentals/05_cdn_and_edge.md) compares push and pull):

| Strategy | Fits | Problem |
|---|---|---|
| **pull** (first viewer triggers the fetch) | millions of videos nobody can predict | the first viewer waits; the long tail misses often |
| **push** (fill edges in advance) | a small, predictable catalogue | wasteful for uploads by everybody |

*Decision:* pull through a shield, plus prefetching the first segments of videos that are about to be shown to many people. If 95 % of the bytes come from the edges, the rest is still 81 Gbit/s at peak; if the shield answers four fifths of that, the object storage sends about 16 Gbit/s.

Netflix sits at the other end: a limited catalogue and predictable demand. It runs its own CDN with servers inside the networks of internet providers and fills them during the quiet hours of the night ([Open Connect overview](https://openconnect.netflix.com/Open-Connect-Overview.pdf)). At $4 million per month it is worth asking for a volume discount and a second CDN. Our own hardware is a question for ten times the traffic.

### 6.5 Counting views

First, define it. "Player started" is easy to fake and counts people who left at once. "30 seconds watched" is stricter. There is no correct answer, only one that you publish and don't change silently. (YouTube, for example, counts a view as soon as a video starts to play, but pays creators by a stricter number called "engaged views" ([help page](https://support.google.com/youtube/answer/2991785), as of December 2026).)

The naive way, `UPDATE videos SET views = views + 1` on each start, fails twice: a viral video turns into one row that thousands of transactions want to lock, and a retried request counts double.

*Our way:* the player sends an event every 10 s. That is 54,000 events per second at peak, 1.8 billion or 360 GB per day. They go to a log, partitioned by `session_id`. A stream job sees all events of a session in one place, counts it once when it passes the threshold, adds up per video, and writes one increment per video every 10 seconds. The raw events stay for 30 days, so the count can be corrected later: a nightly job removes bots and repairs the total.

The page shows a cached number that is up to a minute old. If creators are paid by views, the payment uses the nightly result, never the live counter.

### 6.6 Live video in brief

| | On demand | Live |
|---|---|---|
| encoding | in parallel, may take minutes | at least as fast as real time, no second try |
| manifest | fixed | a new version for every new segment, cached for a second or two |
| caching | long tail is the problem | everybody wants the *same* newest segment at the same moment |
| delay | irrelevant | encoder + segment + distribution + buffer |

The HLS specification tells players not to start closer than three target durations to the end of a live playlist. With 6 s segments that is 18 s of delay, plus encoding. Shorter segments, or segments delivered in parts while they are still being produced (*low-latency HLS*), bring it down to a few seconds. A video *call* needs well under half a second; that is another technology (WebRTC) and another design. Both are designed in full in [case 16](16_live_video_zoom_and_twitch.md): calls in sections 6.1 to 6.6, low-latency HLS in 6.8.

### 6.7 From a video platform to YouTube: subscriptions, comments, Shorts

If the interviewer says "design YouTube", sections 1 to 6.6 are the core. Three more features often come as follow-up questions. Each one looks like a system you already know, and each one differs in one important number.

**Subscriptions: pull, not push.** A viewer opens the page "Subscriptions" and wants the newest videos of 100 channels. The [news feed](04_news_feed.md) offers two ways: write each new video into the list of every subscriber (push), or collect when the page is opened (pull). Assume that 20 % of the 10 million daily viewers open the page once, and that an upload has 1,000 subscribers on average:

| | Work | Result |
|---|---|---|
| Push | 200,000 uploads × 1,000 subscribers | 2,000 writes/s, 6,000/s at peak, and 100 million writes at once for the largest channels |
| Pull | 2 million page views × 100 channels | 20 page views/s, 60/s at peak, so 6,000 small reads/s at peak |

The averages are similar, but the reads come from a cache that holds "the last 20 videos" per channel. One Redis node does about 100,000 simple operations per second, and no channel causes a spike. So we pull, and merge 100 short sorted lists ([k-way merge](../../08-dsa/13_heaps_and_priority_queues.ipynb)). On Twitter the balance is different, because people read their feed many times a day.

The **notification** to the phone is a push in any case, and there the large channel hurts. If 5 million people open the same new video within one minute, that is 83,000 starts per second, against 1,800 for the whole platform. Three measures help: send the messages over ten minutes (8,300 starts per second), fill the CDN with the first segments *before* the first message leaves, and don't notify everybody. (On YouTube a normal subscription brings notifications only for "some uploads"; for more, the viewer has to choose "All" ([help page](https://support.google.com/youtube/answer/3382248), as of January 2027).) How the messages are sent is the topic of [case 06](06_notification_system.md).

**Comments: two levels, two orders.** Assume one comment per 200 plays: 300,000 per day, 9 per second at peak. Writing is easy. Reading is not: every watch page could ask for them, 1,800 times per second.

- *Load them late.* Ask for comments only when the viewer scrolls down. If one in five does, 360 requests per second remain.
- *Keep the tree flat.* A comment belongs to a video, and a reply belongs to a comment. Replies to replies are stored as replies to the same comment. So one page needs two simple queries, never a walk through a deep tree.
- *Newest first* is free: the key is `(video_id, comment_id)` and the ID contains the time. *Top comments* need a score from likes, replies and age. We recalculate the top 500 of a video in the background, every minute for hot videos, and keep them in the cache.
- *A million comments* of 500 bytes are 500 MB under one `video_id`. We split the key into buckets by month, so that no partition grows without limit.
- *Filter before others see it.* A new comment is `pending` until the spam check has run, usually in less than a second. Its author sees it at once, so nobody sends it twice.

**Shorts: the next video has to be there already.** On YouTube, square or vertical videos of up to three minutes count as Shorts ([for uploads since 15 October 2024](https://support.google.com/youtube/answer/15424877)). The viewer swipes, and each swipe is a new start. At 20 seconds per video, half an hour means 90 starts instead of 6. If everybody watched like this, we'd have 27,000 starts per second at peak instead of 1,800.

```mermaid
sequenceDiagram
    participant P as Player
    participant R as Recommendation service
    participant C as CDN
    P->>R: next 10 videos, please
    R-->>P: 10 entries, each with its manifest and cookie
    P->>C: video 1, play
    P->>C: first 2 s of videos 2, 3 and 4
    Note over P: swipe, video 2 starts from memory
    P->>C: rest of video 2, first 2 s of video 5
    P-->>R: watched 1 for 18 s, skipped 2 after 1 s
```

*Reading the diagram:* three things change.

1. The list of the next videos **contains everything needed to play them**, so no swipe waits for the playback service.
2. The player **loads ahead**, but only the first two seconds of the next three videos: 3 × 0.75 MB = 2.25 MB at 3 Mbit/s. More would be thrown away when the viewer leaves, and delivery is our largest cost.
3. The signal goes back **within seconds**. "Skipped after one second" should change the next ten videos, not tomorrow's. How the ranking works is [case 13](13_ml_system_recommendations.md).

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the design does |
|---|---|---|---|
| a transcoding worker dies | nothing; the video is ready some seconds later | leases that run out | another worker repeats one task |
| uploads arrive faster than workers finish | "processing" takes longer | age of the oldest task | add workers; low qualities first; pause re-encoding |
| one damaged or hostile file | a clear error for its owner | dead-letter queue grows | 3 attempts, isolation, limits |
| a CDN region fails | freezing, then errors | rebuffering per CDN and country, *reported by players* | the playback service hands out another CDN's address |
| metadata database fails | no new uploads; playback continues from cache and replicas | error rate | fail over; running videos are not affected |
| a faulty encoder release | green stripes in new videos | automatic quality check per chunk; a small share first | switch `active_version` back |

The metrics that matter come from the **player**, not from the servers: start-up time (p50, p95), share of rebuffering, failed starts, average bitrate, each by country, device, network and CDN. Server dashboards can be green while half of a country watches a spinning circle. For the pipeline: time from `complete` to `ready`, by video length.

**Deleting** is a feature, too. Set the status first (no new plays), purge the CDN, then delete segments and original in the background. Cookies that were already handed out stay valid for a while, so keep them short.

## 8. Trade-offs

| Decision | Alternative | Why | When you'd switch |
|---|---|---|---|
| parts directly to object storage | own upload servers | no traffic through us, durable at once | if processing must overlap with uploading |
| DAG of small idempotent tasks | one job per video | parallel; a failure costs seconds | very short clips: one task is simpler |
| encode the whole ladder at upload | encode when first requested | first viewer doesn't wait | if most videos are never watched (see exercise 3) |
| 6 s segments | 2 s segments | fewer requests, better compression | live with low delay |
| ABR in the player | server chooses | the player knows its buffer and its speed | never for general playback |
| pull CDN with shield | push, own CDN | unpredictable catalogue | small predictable catalogue, or ten times the traffic |
| approximate live count, exact nightly count | transaction per view | hot rows, retries | never at this scale |

## Visualize it

The critical path, seen from the player. Notice how early our own servers leave the conversation:

```mermaid
sequenceDiagram
    participant P as Player
    participant A as Playback service
    participant E as CDN edge
    participant S as Shield and storage
    P->>A: play v_81f
    A->>A: may this viewer watch it?
    A-->>P: manifest URL and signed cookie
    P->>E: manifest
    E-->>P: list of renditions and segments
    P->>E: segment 1 at 0.8 Mbit/s
    E-->>P: from the edge cache, 0.6 MB
    Note over P: first picture, well under 2 s
    P->>E: segment 2 at 1.4 Mbit/s
    E->>S: miss
    S-->>E: segment, stored at the edge
    E-->>P: segment 2
    Note over P: buffer grows, next step up
    P->>E: segment 3 at 3 Mbit/s
    E-->>P: segment 3
    P-)A: events, every 10 s in the background
```

**Reading the diagram:** two round trips go to our backend and the edge before the first segment is requested. For viewers far from our region, the play request is the slowest step (one round trip between continents is about 150 ms), so it is the first candidate for a copy of the service in each region.

## Common mistakes

- **Sending the upload through the app servers.** 21.6 Gbit/s of traffic for nothing → signed URLs and multipart upload.
- **One transcoding job per video.** Slow, and a crash starts from zero → chunks at keyframes, idempotent tasks, a scheduler.
- **Letting the server pick the quality.** It doesn't know the player's buffer → a manifest with all renditions, and the player chooses.
- **Forgetting that segments must line up.** Without common boundaries and keyframes, switching jumps or shows broken pictures → fixed keyframe intervals in all renditions.
- **Drawing a CDN box without numbers.** Say the peak traffic, the hit ratio, what is left for the origin, and the monthly bill.
- **Treating all videos alike.** The top few earn better encoding, the long tail earns cheap storage.
- **Counting views with a row update per play.** One viral row blocks → log, aggregation per window, correction job.
- **Measuring only servers.** Freezing happens on the phone → events from the player.

## Interview corner

**Q1. What if traffic grows 100 times?**

<details><summary>Answer</summary>

Peak delivery becomes 162 Tbit/s and the bill, at the same price, $400 million per month. So the delivery changes first: several CDNs, then own cache servers at internet exchanges and inside provider networks, and better codecs for popular videos. Transcoding needs two million cores at peak, which justifies hardware encoders. The metadata (180,000 starts per second) needs caches and sharding by `video_id`. The *structure* (direct upload, DAG, segments, CDN) stays the same.
</details>

**Q2. A celebrity uploads a video and a million people click within a minute. What happens?**

<details><summary>Answer</summary>

The segments are few files requested by many people, which is the easy case for a CDN, provided that edges and shield coalesce simultaneous misses into one fetch. The play requests are harder: a million per minute is about 17,000 per second, ten times our normal peak. The answer for a public video is the same for everyone, so it is cached in each playback server for a few seconds; only the cookie is personal, and signing needs no database. View counts are safe because they are aggregated before they reach the database.
</details>

**Q3. Why cut the video twice, into chunks for encoding and into segments for playback?**

<details><summary>Answer</summary>

They serve different goals. A chunk is a unit of *work*: long enough that starting a task is not wasteful. A segment is a unit of *delivery*: short enough for a quick start and quick quality changes. One chunk can contain several segments. What they share is that both must begin at a keyframe.
</details>

**Q4. How do you make sure that a private video stays private?**

<details><summary>Answer</summary>

The playback service checks the permission once and issues a signed cookie that is limited to this video's path and to a short time. The CDN verifies the signature at the edge before it looks in its cache, and the signature is not part of the cache key. The storage bucket accepts requests from the CDN only. A viewer can still record the screen; preventing copies needs DRM (encrypted segments and a licence server), which is a different requirement.
</details>

**Q5. A user complains that videos freeze. How do you investigate?**

<details><summary>Answer</summary>

Start with the player events of this session: throughput, buffer level, chosen rendition, CDN edge. Then compare groups: is rebuffering higher for the same provider, country, device model, app version or edge? One provider points to the network or peering, one device to a decoder problem, one app version to a changed ABR algorithm. If only high renditions freeze, the player overestimates the speed; if even the lowest freezes, the connection is too slow or the edge is overloaded.
</details>

**Q6. Can you make an uploaded video available before the upload has finished?**

<details><summary>Answer</summary>

Yes, if the client (or an upload server) cuts the file at keyframes and each piece is processed as it arrives. Viewers could even start watching while the end is being uploaded, as in live streaming. The price: a scheduler that works with an unknown number of chunks, processing work that is wasted when the upload is aborted, and files whose index is stored at the *end* (common for MP4 files from phones), which can't be read before the last part is there.
</details>

## Exercises

### Exercise 1 — a language-learning app (easy)

An app has 2 million daily users who watch 10 minutes each at 1.5 Mbit/s on average. Calculate the viewers at the same time (average and peak), the peak traffic, and the monthly volume. What does the CDN cost at $0.03 per GB?

<details><summary>Solution</summary>

- 2 M × 600 s = 1.2 × 10⁹ s per day; ÷ 10⁵ = **12,000** on average, **36,000** at peak.
- 36,000 × 1.5 Mbit/s = **54 Gbit/s**.
- 1.2 × 10⁹ s × 1.5 Mbit/s ÷ 8 = 225 TB per day, **6.75 PB per month**.
- 6.75 million GB × $0.03 = **about $200,000 per month**.

A commercial pull CDN is the right choice. The catalogue is small, so its hit ratio will be excellent.
</details>

### Exercise 2 — the buffer (medium)

A player has 12 s in its buffer. Throughput is 4 Mbit/s and segments last 6 s. How does the buffer change per segment at 3 and at 5 Mbit/s? How many segments at 5 Mbit/s can it download before it freezes? Why could it still be sensible to load one at 5?

<details><summary>Solution</summary>

- 3 Mbit/s: 18 Mbit take 4.5 s. The buffer changes by 6 − 4.5 = **+1.5 s** per segment.
- 5 Mbit/s: 30 Mbit take 7.5 s. The buffer changes by **−1.5 s** per segment.
- The player freezes if a download takes longer than the buffer lasts. Before the downloads, the buffer is 12, 10.5, 9, 7.5 and 6 s. The first four downloads fit (the fourth one just barely), the fifth (7.5 s with 6 s in the buffer) freezes for 1.5 s. So **four**.
- With a full buffer, the player can afford to lose a little for better quality. A buffer-based algorithm does exactly that: up when there is plenty, down before it gets critical.
</details>

### Exercise 3 — encode later? (medium)

Assume that 60 % of all uploads are never watched after the first day. A colleague proposes to encode only 360p at upload and the other renditions when somebody first asks for them. What do you save, what do you risk, and what do you propose?

<details><summary>Solution</summary>

- **Saves:** the renditions at 0.3, 1.4, 3 and 5 Mbit/s are 9.7 of 10.5 Mbit/s, so 92 % of the storage for videos nobody watches, and most of their computing. That is about 0.6 × 0.92 = 55 % of the 34 PB per year.
- **Risks:** the first viewers get 360p on a TV. A video that suddenly becomes popular triggers its encoding exactly when the load is highest.
- **Proposal:** a middle way. Encode 360p and 720p at upload. Create the rest when a video has, say, 10 views or when its owner has many followers, with a high priority in the queue. Delete high renditions of videos that were not watched for a year; the original stays, so they can be made again.
</details>

### Exercise 4 — the pipeline is late (medium)

After a big sports event, uploads are five times the normal peak for one hour. The worker fleet is sized for the normal peak and can't grow. How big is the backlog after the hour, and how long does it take to clear at half of the normal peak load afterwards? What do users see, and what can you do?

<details><summary>Solution</summary>

Let the capacity be 1 (normal peak). During the hour, work arrives at rate 5 and is done at rate 1: the backlog is **4 hours of full capacity**. Afterwards, load 0.5 leaves 0.5 for the backlog, so it takes **8 hours**.

With a single line, a clip uploaded at the end waits about 4 hours. Better: encode 360p and 480p first. They are 2.2 of 10.5 Mbit/s of the ladder, and if work grows with the bitrate, about 21 % of the work. For five times the load that is 5 × 0.21 = 1.05 of the capacity: videos become watchable almost without delay, and high qualities follow at night. Also: pause archive re-encoding, use a faster encoder preset for a while, and limit uploads per account.
</details>

### Exercise 5 — a new codec for everyone? (hard)

Marketing wants *all* videos in the new codec of section 6.4, "to save 30 % of the traffic bill". Use the numbers from this lesson: 1.2 million uploaded minutes per day and 1.8 × 10¹⁰ watched seconds per day. Compare the cost with the best possible saving, then find a better plan. Assume that 5 % of the videos collect 90 % of the watching time.

<details><summary>Solution</summary>

- **Cost for all:** 1.2 M minutes × $0.05 = **$60,000 per day**, and 100 instead of 10 core-minutes per minute: a fleet that is eleven times larger (10 + 100).
- **Best possible saving:** 6.75 PB per day × 30 % × $0.02 per GB = **$40,500 per day**, if every device could play the codec. The plan loses money.
- **Top 5 % only:** the cost falls to $3,000 per day, the saving to 90 % of $40,500 = **$36,450 per day**. That is excellent, even if only half of the devices support the codec ($18,225).
- You can't know the top 5 % at upload. So encode everything in the basic codec, and trigger the new one by views and growth. Views before that moment are not saved, which makes a quick trigger valuable. Storage of the additional files costs little, because there are few of them.
</details>

## Recap

- Bytes and metadata take different paths: parts go straight to object storage, playback comes from the CDN.
- Resumable upload = numbered parts + a list of stored parts + `complete`.
- Transcoding is a DAG of small idempotent tasks, cut at keyframes. Parallel work turns minutes into seconds, and a crash costs one task.
- Segments with equal boundaries plus a manifest make adaptive playback possible. The player decides, using throughput and buffer level.
- Delivery is the biggest bill. Spend computing on popular videos, and save storage on forgotten ones.
- Versioned, unchangeable file names make caching, re-encoding and rollback simple.
- Count from events in windows, publish a definition, correct at night.
- Measure start-up time and rebuffering in the player.
- YouTube on top of it: pull for the subscription page, a flat comment tree with a prepared top list, and the next three Shorts loaded ahead.

## Go deeper

- [SVE: Distributed Video Processing at Facebook Scale (SOSP 2017)](https://www.cs.princeton.edu/~wlloyd/papers/sve-sosp17.pdf) — the pipeline as a DAG, processing during the upload, and what they do under overload.
- [Warehouse-Scale Video Acceleration (ASPLOS 2021)](https://research.google/pubs/warehouse-scale-video-acceleration-co-design-and-deployment-in-the-wild/) — YouTube's transcoding workload and the chips built for it.
- [A Buffer-Based Approach to Rate Adaptation (SIGCOMM 2014)](https://yuba.stanford.edu/~nickm/papers/sigcomm2014-video.pdf) — why the buffer level is a better signal than the measured speed.
- [Netflix Open Connect overview](https://openconnect.netflix.com/Open-Connect-Overview.pdf) — a CDN of one's own, filled at night; six pages.
- [RFC 8216 — HTTP Live Streaming](https://www.rfc-editor.org/rfc/rfc8216.html) — sections 2 to 4 are enough to read any playlist.
- [Video Stream Quality Impacts Viewer Behavior (IMC 2012)](https://people.cs.umass.edu/~ramesh/Site/HOME_files/imc208-krishnan.pdf) — the numbers behind "two seconds".

**Next:** [lesson 08 — Search autocomplete](08_search_autocomplete.md).
