# 10 · System design

> **Status: complete (2027-01-02).** All 21 fundamentals lessons (eight with a lab), 22 case studies (four with a lab), 8 low-level design lessons, 39 assignments and the interview bank (106 questions) are written and checked. Every lesson follows the [lesson format](../README.md#how-lessons-work); the labs run offline in seconds.

System design is the skill of turning a vague wish ("build something like WhatsApp") into a structure of servers, data stores and queues that you can defend with numbers. This track teaches a method that works for every question, the building blocks with their prices and limits, and 22 systems designed from the first question to the trade-offs. A section on **low-level design** covers the other kind of design interview: classes, rules and threads in one program, with tested code. The assignments let you do the same on your own, and score yourself.

**Prerequisites:** [Databases](../02-core-cs/01-databases/README.md) and [networking](../02-core-cs/03-networking/README.md). For case study 08 also [tries](../08-dsa/17_tries.ipynb), for 13 the [machine learning track](../05-machine-learning/README.md), for 14 the [Gen AI track](../07-gen-ai/README.md).
**Format:** Markdown with mermaid diagrams, plus notebook labs for estimation, caching, consistent hashing, rate limiting, retries and tail latency.

**Start here:** [How to approach system design](01-fundamentals/00_how_to_approach_system_design.md), then the fundamentals in order. After each lesson, do [its assignment](03-assignments/assignments.md) with a timer. Mix in the case studies as in the plan below, and always try the problem yourself **before** you read the solution.

## Map of the track

```mermaid
flowchart TD
    A["Method: seven steps,<br/>estimates (00, 01)"] --> B["Grow: scaling,<br/>load balancing, caching,<br/>CDN (02–05)"]
    B --> C["Data: databases,<br/>partitioning,<br/>consistency (06–08)"]
    B --> D["Connect: queues,<br/>API design (09, 10)"]
    C --> E["Survive: rate limits,<br/>resilience, observability,<br/>security (11–14)"]
    D --> E
    E --> F["Larger parts: storage,<br/>streams, search, services,<br/>IDs, regions (15–20)"]
    F --> G["22 case studies"]
    G --> H["14 design problems<br/>and mock interviews"]
    L["Low-level design:<br/>8 programs,<br/>4 timed problems"] --> H
```

*Reading the diagram:* the numbers are the lessons. Each block is a group of tools that solves one kind of problem. You don't have to wait for the end of the chain: the first case study fits right after lesson 04. Low-level design needs only Python, so you can begin with it at any time.

## Study plan: 6 weeks at 11–13 hours a week, then 5 more if you like

| Week | Lessons, each with its assignment | Case studies and problems |
|---|---|---|
| 1 | 00–04: method, estimates, scaling, load balancing, caching | 01 URL shortener |
| 2 | 05–08: CDN, databases, partitioning, consistency | 03 Key–value store |
| 3 | 09–12: queues, API design, rate limiting, resilience | 02 Rate limiter, 04 News feed |
| 4 | 13–15 and 18: observability, security, storage, microservices | 05 Chat, 06 Notifications |
| 5 | 16–17 (stretch): streams, search | 07 Video, 10 Ride sharing, 11 Payments; [mock interviews](interview.md#mock-interview-plan) 1 and 2 |
| 6 | review with the [interview bank](interview.md) | 08 Autocomplete, 09 Crawler, 13 Recommendations, 14 LLM platform; mocks 3 and 4 |

These six weeks are enough for most interviews. The second round goes deeper, and the weeks can change places:

| Week | Lessons | Case studies and problems |
|---|---|---|
| 7 | 19–20: IDs and clocks, several regions, with their labs and assignments | 15 Instagram, 18 Online shop |
| 8 | Low-level design 01–04 | 16 Live video; LD-01, LD-02 |
| 9 | Low-level design 05–08 | LD-03, LD-04; DP-14 Room booking |
| 10 | – | 17 Maps, 19 Ad clicks, 21 Message queue (each with its lab), 22 Object storage |
| 11 | – | 20 Stock exchange with its lab, 12 Job scheduler; four of the problems DP-09 to DP-13 |

Does your interview have a round about classes and code ("design a parking lot")? Then do weeks 8 and 9 first.

Afterwards, solve one problem a week to stay in practice: mocks 5 and 6, and the two hardest problems ([DP-03 File sync](03-assignments/DP-03_file_sync_dropbox.md) and [DP-04 Collaborative editor](03-assignments/DP-04_collaborative_editor_google_docs.md)).

**Only three weeks, about 8 hours each?** Read lessons 00, 01, 02, 04, 06, 07, 08, 09, 10 and 11, work through case studies 01, 02, 04, 10 and 11, and do mocks 1, 2 and 4. From the other lessons, read the recap and the interview corner.

**Which block for which problem?** The interview bank has a [decision tree](interview.md#what-is-overloaded-and-what-helps) that starts from the symptom, and a page of [numbers to know by heart](interview.md#numbers-to-know-by-heart).

## Which lesson for which product?

Interviewers ask for products, the lessons are named after the problem. Here is the translation. "Try" means: a problem to solve with a timer, with a rubric and a reference outline.

| Asked for | Read | Then try or compare |
|---|---|---|
| YouTube, Netflix | [07 Video streaming platform](02-case-studies/07_video_streaming_platform.md) (section 6.7: subscriptions, comments, Shorts) | [13 Recommendations](02-case-studies/13_ml_system_recommendations.md) |
| WhatsApp, Messenger, Slack, Discord | [05 Chat and messaging](02-case-studies/05_chat_and_messaging.md) | [06 Notification system](02-case-studies/06_notification_system.md) |
| Twitter / X, Facebook feed | [04 News feed](02-case-studies/04_news_feed.md) | [08 Autocomplete](02-case-studies/08_search_autocomplete.md), section on trends |
| Instagram | [15 Photo sharing](02-case-studies/15_photo_sharing_instagram.md) | try [DP-02](03-assignments/DP-02_photo_sharing_instagram.md) first |
| Snowflake IDs, UUIDs | fundamentals [19 Unique IDs and clocks](01-fundamentals/19_unique_ids_and_clocks.md) | [01 URL shortener](02-case-studies/01_url_shortener.md), short codes |
| Zoom, Google Meet, Twitch, YouTube Live | [16 Live video](02-case-studies/16_live_video_zoom_and_twitch.md) | [07](02-case-studies/07_video_streaming_platform.md), section 6.6 |
| Uber, Ola, "who is near me?" | [10 Ride sharing and geospatial](02-case-studies/10_ride_sharing_and_geospatial.md) | try [DP-08 Food delivery](03-assignments/DP-08_food_delivery.md) |
| Google Maps | [17 Maps and navigation](02-case-studies/17_maps_and_navigation.md) | [10](02-case-studies/10_ride_sharing_and_geospatial.md) |
| Amazon, flash sale | [18 Online shop](02-case-studies/18_online_shop_and_flash_sales.md) | [11 Payment system](02-case-studies/11_payment_system.md) |
| Stripe, wallet, UPI | [11 Payment system](02-case-studies/11_payment_system.md) | |
| Ticketmaster, BookMyShow | try [DP-05](03-assignments/DP-05_ticket_booking_ticketmaster.md) | [low-level design 06](04-low-level-design/06_ticket_booking_with_threads.ipynb), the same with threads |
| Dropbox, Google Drive | try [DP-03](03-assignments/DP-03_file_sync_dropbox.md) | [22 Object storage](02-case-studies/22_object_storage.md) |
| Google Docs | try [DP-04](03-assignments/DP-04_collaborative_editor_google_docs.md) | |
| Google Search | [09 Web crawler](02-case-studies/09_web_crawler.md) and [17 Search systems](01-fundamentals/17_search_systems.md) | [08 Autocomplete](02-case-studies/08_search_autocomplete.md) |
| bit.ly, TinyURL, Pastebin | [01 URL shortener](02-case-studies/01_url_shortener.md) | try [DP-01](03-assignments/DP-01_pastebin.md) |
| Redis, DynamoDB, Cassandra | [03 Key–value store and cache](02-case-studies/03_distributed_key_value_store_and_cache.md) | [07 Partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md) |
| Kafka | [21 Distributed message queue](02-case-studies/21_distributed_message_queue.md) | [09 Queues and streaming](01-fundamentals/09_message_queues_and_streaming.md) |
| S3 | [22 Object storage](02-case-studies/22_object_storage.md) | [15 Storage](01-fundamentals/15_storage_and_data_platforms.md) |
| Google Ads, trending topics | [19 Ad clicks and top-k](02-case-studies/19_ad_clicks_and_top_k.md) | [16 Stream processing](01-fundamentals/16_batch_and_stream_processing.md) |
| a stock exchange | [20 Stock exchange](02-case-studies/20_stock_exchange.md) | |
| cron, Airflow | [12 Job scheduler](02-case-studies/12_distributed_job_scheduler.md) | |
| Datadog, a logging system | try [DP-07](03-assignments/DP-07_metrics_and_logging_system.md) | [13 Observability](01-fundamentals/13_observability.md) |
| a game leaderboard | try [DP-06](03-assignments/DP-06_game_leaderboard.md) | |
| ChatGPT, an assistant for company documents | [14 LLM application platform](02-case-studies/14_llm_application_platform.md) | |
| LeetCode, an online judge | try [DP-09](03-assignments/DP-09_online_judge.md) | [12 Distributed job scheduler](02-case-studies/12_distributed_job_scheduler.md) |
| Reddit, Hacker News | try [DP-10](03-assignments/DP-10_threaded_comments_and_votes.md) | [04 News feed](02-case-studies/04_news_feed.md) |
| Tinder, a dating app | try [DP-11](03-assignments/DP-11_dating_app.md) | [10 Ride sharing and geospatial](02-case-studies/10_ride_sharing_and_geospatial.md) |
| TikTok, Reels, Shorts | try [DP-12](03-assignments/DP-12_short_video_feed.md) | [13 Recommendations](02-case-studies/13_ml_system_recommendations.md) |
| Gmail, Outlook | try [DP-13](03-assignments/DP-13_email_service.md) | [17 Search systems](01-fundamentals/17_search_systems.md) |
| Airbnb, Booking.com | try [DP-14](03-assignments/DP-14_room_booking.md) | [DP-05](03-assignments/DP-05_ticket_booking_ticketmaster.md), the same with seats |
| parking lot, elevator, Splitwise, chess | section 04, low-level design: [parking lot](04-low-level-design/03_parking_lot.ipynb), [elevator](04-low-level-design/04_elevator.ipynb), [Splitwise](04-low-level-design/05_expense_sharing_splitwise.ipynb), [chess](04-low-level-design/07_chess.ipynb) | |

## Curriculum

### 01-fundamentals

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 00 | [How to approach system design](01-fundamentals/00_how_to_approach_system_design.md) | Core | markdown | framework; what interviewers assess; time management; communication | ready |
| 01 | [Estimation and latency numbers](01-fundamentals/01_estimation_and_latency_numbers.md) · [lab](01-fundamentals/01_estimation_and_latency_numbers_lab.ipynb) | Core | markdown + lab | powers of two; latency numbers; QPS/storage/bandwidth; peak vs average | ready |
| 02 | [Scalability, availability and reliability](01-fundamentals/02_scalability_availability_reliability.md) | Core | markdown | vertical vs horizontal; statelessness; availability math (series/parallel); SLI/SLO/SLA; redundancy | ready |
| 03 | [Load balancing and proxies](01-fundamentals/03_load_balancing_and_proxies.md) | Core | markdown | L4 vs L7; algorithms; health checks; sticky sessions; reverse proxies; API gateways; global load balancing | ready |
| 04 | [Caching](01-fundamentals/04_caching.md) · [lab](01-fundamentals/04_caching_lab.ipynb) | Core | markdown + lab | where to cache; cache-aside, read-through, write-through, write-back; eviction; invalidation; stampedes; hot keys | ready |
| 05 | [CDN and edge](01-fundamentals/05_cdn_and_edge.md) | Core | markdown | push vs pull; cache keys/TTLs; edge compute; media delivery | ready |
| 06 | [Databases in system design](01-fundamentals/06_databases_in_system_design.md) | Core | markdown | SQL vs NoSQL decision matrix; access patterns; denormalisation; read replicas; polyglot persistence | ready |
| 07 | [Replication, partitioning and consistent hashing](01-fundamentals/07_replication_partitioning_consistent_hashing.md) · [lab](01-fundamentals/07_replication_partitioning_consistent_hashing_lab.ipynb) | Core | markdown + lab | replication lag; range/hash/directory partitioning; hot spots; rebalancing; the consistent-hash ring | ready |
| 08 | [Consistency, CAP and consensus](01-fundamentals/08_consistency_cap_and_consensus.md) | Core | markdown | consistency models; CAP/PACELC; quorums; leader election; Raft intuition; 2PC vs sagas; Lamport/vector clocks | ready |
| 09 | [Message queues and streaming](01-fundamentals/09_message_queues_and_streaming.md) | Core | markdown | queues vs pub/sub vs logs; the Kafka model; delivery semantics; idempotent consumers; backpressure; DLQs; CDC/outbox | ready |
| 10 | [API design](01-fundamentals/10_api_design.md) | Core | markdown | REST conventions; offset vs cursor pagination; versioning; idempotency keys; gRPC/GraphQL trade-offs; webhooks | ready |
| 11 | [Rate limiting](01-fundamentals/11_rate_limiting.md) · [lab](01-fundamentals/11_rate_limiting_lab.ipynb) | Core | markdown + lab | token/leaky bucket; fixed/sliding window; sliding log; distributed limiting with Redis | ready |
| 12 | [Resilience patterns](01-fundamentals/12_resilience_patterns.md) · [lab](01-fundamentals/12_resilience_patterns_lab.ipynb) | Core | markdown + lab | timeouts; retries with backoff and jitter; circuit breakers; bulkheads; load shedding; graceful degradation | ready |
| 13 | [Observability](01-fundamentals/13_observability.md) · [lab](01-fundamentals/13_observability_lab.ipynb) | Core | markdown + lab | logs/metrics/traces; RED/USE; tail latency (p50, p95, p99); SLO alerting; error budgets | ready |
| 14 | [Security fundamentals](01-fundamentals/14_security_fundamentals.md) | Core | markdown | authN vs authZ; sessions vs JWT; OAuth2/OIDC flows; encryption; secrets; OWASP Top 10; multi-tenancy | ready |
| 15 | [Storage and data platforms](01-fundamentals/15_storage_and_data_platforms.md) | Core | markdown | block/file/object storage; blob design; lake vs warehouse vs lakehouse (Delta/Iceberg); OLTP vs OLAP; columnar | ready |
| 16 | [Batch and stream processing](01-fundamentals/16_batch_and_stream_processing.md) | Stretch | markdown | MapReduce; Spark DAGs; Flink/Kafka Streams; windows and watermarks; lambda vs kappa | ready |
| 17 | [Search systems](01-fundamentals/17_search_systems.md) | Stretch | markdown | inverted index; BM25 ranking; Elasticsearch shards/replicas; typeahead basics | ready |
| 18 | [Microservices and architecture patterns](01-fundamentals/18_microservices_and_architecture_patterns.md) | Core | markdown | monolith vs microservices vs modular monolith; service discovery; BFF; sidecars/mesh; event sourcing/CQRS; sagas; strangler fig | ready |
| 19 | [Unique IDs and clocks](01-fundamentals/19_unique_ids_and_clocks.md) · [lab](01-fundamentals/19_unique_ids_and_clocks_lab.ipynb) | Core | markdown + lab | auto-increment; ticket servers; UUIDv4 and v7; ULID; Snowflake bit by bit; clocks that jump back; index locality | ready |
| 20 | [Systems in several regions](01-fundamentals/20_multi_region_systems.md) · [lab](01-fundamentals/20_multi_region_systems_lab.ipynb) | Core | markdown + lab | active–passive, active–active; replication delay and conflicts; home region; data residency; cells; failover drills | ready |

### 02-case-studies

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [URL shortener](02-case-studies/01_url_shortener.md) | Core | markdown | unique short codes (counter ranges, hashing, random); 301 vs 302; read-heavy caching; expiry and abuse | ready |
| 02 | [Rate limiter service](02-case-studies/02_rate_limiter_service.md) | Core | markdown | exact vs fast counting; token leases; fail open or closed; hot customers; several regions | ready |
| 03 | [Distributed key–value store and cache](02-case-studies/03_distributed_key_value_store_and_cache.md) | Core | markdown | quorums; version vectors; hinted handoff and repair; LSM storage engine; what changes for a cache | ready |
| 04 | [News feed](02-case-studies/04_news_feed.md) | Core | markdown | fan-out on write vs read; the celebrity problem | ready |
| 05 | [Chat and messaging](02-case-studies/05_chat_and_messaging.md) | Core | markdown | WebSockets; presence; ordering; receipts | ready |
| 06 | [Notification system](02-case-studies/06_notification_system.md) | Core | markdown | priorities; preferences and quiet hours; provider failures and duplicates; push as a hint; campaigns | ready |
| 07 | [Video streaming platform](02-case-studies/07_video_streaming_platform.md) | Core | markdown | upload/transcode pipeline; adaptive bitrate; CDN | ready |
| 08 | [Search autocomplete](02-case-studies/08_search_autocomplete.md) | Core | markdown | latency budget; precomputed lists vs tries; counting pipeline; trends; replicate or shard | ready |
| 09 | [Web crawler](02-case-studies/09_web_crawler.md) | Core | markdown | frontier with politeness; robots.txt; Bloom filter for seen addresses; near-duplicates; traps; revisit plan | ready |
| 10 | [Ride sharing and geospatial](02-case-studies/10_ride_sharing_and_geospatial.md) | Core | markdown | geohash/quadtree; matching | ready |
| 11 | [Payment system](02-case-studies/11_payment_system.md) | Core | markdown | ledgers; idempotency; reconciliation | ready |
| 12 | [Distributed job scheduler](02-case-studies/12_distributed_job_scheduler.md) | Stretch | markdown | finding due jobs; leases, heartbeats and fencing; at-least-once runs; time zones; missed runs | ready |
| 13 | [ML system: recommendations](02-case-studies/13_ml_system_recommendations.md) | Core | markdown | candidate generation → ranking → re-ranking; feature store; online/offline | ready |
| 14 | [LLM application platform](02-case-studies/14_llm_application_platform.md) | Core | markdown | RAG chatbot at scale; GPU serving; batching and caching; evals; guardrails; cost | ready |
| 15 | [Photo sharing: Instagram](02-case-studies/15_photo_sharing_instagram.md) | Core | markdown | uploads and sizes; stories that expire; likes and counters; explore page | ready |
| 16 | [Live video: Zoom and Twitch](02-case-studies/16_live_video_zoom_and_twitch.md) | Core | markdown | WebRTC; STUN/TURN; SFU; quality per viewer; live chat | ready |
| 17 | [Maps and navigation](02-case-studies/17_maps_and_navigation.md) · [lab](02-case-studies/17_maps_and_navigation_lab.ipynb) | Stretch | markdown + lab | map tiles; routing on a huge graph; arrival time; live traffic | ready |
| 18 | [Online shop and flash sales](02-case-studies/18_online_shop_and_flash_sales.md) | Core | markdown | catalogue; cart; stock reservation; checkout as a saga; waiting room | ready |
| 19 | [Ad clicks and top-k](02-case-studies/19_ad_clicks_and_top_k.md) · [lab](02-case-studies/19_ad_clicks_and_top_k_lab.ipynb) | Core | markdown + lab | windows and late events; duplicates; exact and approximate counts; trends | ready |
| 20 | [Stock exchange](02-case-studies/20_stock_exchange.md) · [lab](02-case-studies/20_stock_exchange_lab.ipynb) | Stretch | markdown + lab | order book; one ordered log; replay and standby; fair market data | ready |
| 21 | [Distributed message queue](02-case-studies/21_distributed_message_queue.md) · [lab](02-case-studies/21_distributed_message_queue_lab.ipynb) | Stretch | markdown + lab | log segments; replicas in sync; consumer groups; tiered storage | ready |
| 22 | [Object storage](02-case-studies/22_object_storage.md) | Stretch | markdown | metadata apart from data; erasure coding; multipart uploads; repair | ready |

### 03-assignments

| # | Assignments | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| SD-00 … SD-20 | [Lesson assignments](03-assignments/assignments.md#lesson-assignments) | Core (16, 17: Stretch) | markdown | one new scenario per fundamentals lesson; rubric, hint ladder, reference outline | ready |
| DP-01 … DP-14 | [Design problems](03-assignments/assignments.md#design-problems) | Core | markdown | Pastebin, photo sharing, file sync, collaborative editor, ticket booking, leaderboard, metrics and logging, food delivery, online judge, threaded comments, dating app, short-video feed, e-mail, room booking | ready |
| LD-01 … LD-04 | [Low-level design problems](03-assignments/assignments.md#low-level-design-problems) | Core | markdown | vending machine, library, text editor with undo, snakes and ladders | ready |

### 04-low-level-design

The other kind of design interview: classes and working code instead of servers and queues. Every lesson builds a small, tested program in Python.

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Method and class diagrams](04-low-level-design/01_method_and_class_diagrams.ipynb) | Core | notebook | seven steps; from nouns to classes; enough UML; what gets scored | ready |
| 02 | [Patterns in interviews](04-low-level-design/02_patterns_in_interviews.ipynb) | Core | notebook | strategy; state; observer; factory; decorator; command; composite; singleton and its price | ready |
| 03 | [Parking lot](04-low-level-design/03_parking_lot.ipynb) | Core | notebook | sizes and spots; tickets and prices; strategies; a Rust version | ready |
| 04 | [Elevator](04-low-level-design/04_elevator.ipynb) | Core | notebook | state machine; scheduling several cars; measured waiting times | ready |
| 05 | [Expense sharing: Splitwise](04-low-level-design/05_expense_sharing_splitwise.ipynb) | Core | notebook | split types; money without rounding errors; simplifying debts | ready |
| 06 | [Ticket booking with threads](04-low-level-design/06_ticket_booking_with_threads.ipynb) | Core | notebook | seat holds that expire; a race shown and fixed; locks | ready |
| 07 | [Chess](04-low-level-design/07_chess.ipynb) | Stretch | notebook | pieces and moves; check and checkmate; undo | ready |
| 08 | [Thread-safe cache and logger](04-low-level-design/08_thread_safe_cache_and_logger.ipynb) | Core | notebook | LRU with expiry; logging library; publish and subscribe | ready |

## Track files

- [`interview.md`](interview.md) — 106 questions that connect several lessons (basic → intermediate → advanced, then the newer systems and low-level design), 24 trade-off flashcards, the numbers to know, phrases that help or hurt, and a plan for six mock interviews with a scoring sheet

## Sources and further study

All links were checked online in January 2027.

- [System Design Primer](https://github.com/donnemartin/system-design-primer)
- [ByteByteGo blog](https://blog.bytebytego.com/)
- [Hello Interview — system design](https://www.hellointerview.com/learn/system-design/in-a-hurry/introduction)
- [Designing Data-Intensive Applications](https://dataintensive.net/)
- [Google SRE books](https://sre.google/books/)
- [AWS Well-Architected](https://aws.amazon.com/architecture/well-architected/)
- [Raft](https://raft.github.io/)
- [Jepsen](https://jepsen.io/)
- [Latency numbers every programmer should know](https://gist.github.com/jboner/2841832)
- [Scaling Memcache at Facebook (NSDI '13)](https://www.usenix.org/conference/nsdi13/technical-sessions/presentation/nishtala)
- [Netflix TechBlog](https://netflixtechblog.com/)
