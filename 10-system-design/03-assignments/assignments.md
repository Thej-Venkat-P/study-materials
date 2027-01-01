# System design assignments

updated: 2027-01-02 · One assignment for each of the 21 fundamentals lessons (SD-00 to SD-20), fourteen full design problems that combine several lessons (DP-01 to DP-14), and four low-level design problems (LD-01 to LD-04).

## How to use these

1. **Time-box it:** 45 minutes, like an interview slot.
2. **Design before you look:** write your answer first — requirements, estimates, API, data model, a diagram, deep dives, trade-offs. Paper, a markdown file or a drawing tool such as [Excalidraw](https://excalidraw.com/) all work.
3. **Score yourself** against the **rubric**, which lists what interviewers look for.
4. **Stuck?** Open one **hint** at a time.
5. **Compare** with the **reference outline**. There are many good designs: check that you covered the same *concerns*, not that you made the same choices.

## Lesson assignments

Do each one right after its lesson. The scenario is always a new one, so the lesson's own example doesn't give the answer away.

| # | Assignment | Practises | Time | Level |
|---|---|---|---|---|
| SD-00 | [Run the framework on a meeting-room booking service](SD-00_how_to_approach_system_design.md) | [00 — How to approach system design](../01-fundamentals/00_how_to_approach_system_design.md) | 60 min | Core |
| SD-01 | [Size a platform for smart electricity meters](SD-01_estimation_and_latency_numbers.md) | [01 — Estimation and latency numbers](../01-fundamentals/01_estimation_and_latency_numbers.md) | 45 min | Core |
| SD-02 | [Keep an exam-results portal alive on results day](SD-02_scalability_availability_reliability.md) | [02 — Scalability, availability and reliability](../01-fundamentals/02_scalability_availability_reliability.md) | 45 min | Core |
| SD-03 | [Design the front door of a telemedicine platform](SD-03_load_balancing_and_proxies.md) | [03 — Load balancing and proxies](../01-fundamentals/03_load_balancing_and_proxies.md) | 45 min | Core |
| SD-04 | [Caching for a product catalogue](SD-04_caching.md) | [04 — Caching](../01-fundamentals/04_caching.md) | 45 min | Core |
| SD-05 | [Shipping a game update to five million players](SD-05_cdn_and_edge.md) | [05 — CDN and edge](../01-fundamentals/05_cdn_and_edge.md) | 45 min | Core |
| SD-06 | [Choosing the data stores for a parcel service](SD-06_databases_in_system_design.md) | [06 — Databases in system design](../01-fundamentals/06_databases_in_system_design.md) | 45 min | Core |
| SD-07 | [Partitioning the activity data of 30 million fitness bands](SD-07_replication_partitioning_consistent_hashing.md) | [07 — Replication, partitioning and consistent hashing](../01-fundamentals/07_replication_partitioning_consistent_hashing.md) | 50 min | Core |
| SD-08 | [Gift cards in three regions](SD-08_consistency_cap_and_consensus.md) | [08 — Consistency, CAP and consensus](../01-fundamentals/08_consistency_cap_and_consensus.md) | 50 min | Core |
| SD-09 | [Delivering hospital lab results to six systems](SD-09_message_queues_and_streaming.md) | [09 — Message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md) | 60 min | Core |
| SD-10 | [A public booking API for car parks](SD-10_api_design.md) | [10 — API design](../01-fundamentals/10_api_design.md) | 60 min | Core |
| SD-11 | [Fair limits for a weather-data API](SD-11_rate_limiting.md) | [11 — Rate limiting](../01-fundamentals/11_rate_limiting.md) | 45 min | Core |
| SD-12 | [Comparing flight prices with 20 slow partners](SD-12_resilience_patterns.md) | [12 — Resilience patterns](../01-fundamentals/12_resilience_patterns.md) | 60 min | Core |
| SD-13 | [Watching the login path of an online bank](SD-13_observability.md) | [13 — Observability](../01-fundamentals/13_observability.md) | 50 min | Core |
| SD-14 | [Sharing documents between companies without leaking one](SD-14_security_fundamentals.md) | [14 — Security fundamentals](../01-fundamentals/14_security_fundamentals.md) | 60 min | Core |
| SD-15 | [One data platform for a supermarket chain](SD-15_storage_and_data_platforms.md) | [15 — Storage and data platforms](../01-fundamentals/15_storage_and_data_platforms.md) | 60 min | Core |
| SD-16 | [A live readership dashboard for a news site](SD-16_batch_and_stream_processing.md) | [16 — Batch and stream processing](../01-fundamentals/16_batch_and_stream_processing.md) | 60 min | Stretch |
| SD-17 | [Search on a job-ads site](SD-17_search_systems.md) | [17 — Search systems](../01-fundamentals/17_search_systems.md) | 45 min | Stretch |
| SD-18 | [Splitting the monolith of a travel-booking site](SD-18_microservices_and_architecture_patterns.md) | [18 — Microservices and architecture patterns](../01-fundamentals/18_microservices_and_architecture_patterns.md) | 60 min | Core |
| SD-19 | [Receipt numbers for 6,000 tills](SD-19_unique_ids_and_clocks.md) | [19 — Unique IDs and clocks](../01-fundamentals/19_unique_ids_and_clocks.md) | 45 min | Core |
| SD-20 | [Online exams that survive the loss of a region](SD-20_multi_region_systems.md) | [20 — Systems in several regions](../01-fundamentals/20_multi_region_systems.md) | 60 min | Core |

## Design problems

These are complete interview questions without a lesson of their own. Start them when you have read the fundamentals and a few [case studies](../README.md#02-case-studies). The [interview bank](../interview.md#mock-interview-plan) puts six of them into a mock-interview plan with interruptions and a scoring sheet.

| # | Problem | Combines lessons | Time | Difficulty |
|---|---|---|---|---|
| DP-01 | [Pastebin: text that disappears on time](DP-01_pastebin.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [05](../01-fundamentals/05_cdn_and_edge.md), [06](../01-fundamentals/06_databases_in_system_design.md), [14](../01-fundamentals/14_security_fundamentals.md), [15](../01-fundamentals/15_storage_and_data_platforms.md) | 45 min | easier |
| DP-02 | [Photo sharing: heavy pictures, light feeds and honest counters](DP-02_photo_sharing_instagram.md) | [04](../01-fundamentals/04_caching.md), [05](../01-fundamentals/05_cdn_and_edge.md), [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [15](../01-fundamentals/15_storage_and_data_platforms.md) | 60 min | medium |
| DP-03 | [File sync: the same folder on every device, and nobody's work lost](DP-03_file_sync_dropbox.md) | [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [08](../01-fundamentals/08_consistency_cap_and_consensus.md), [10](../01-fundamentals/10_api_design.md), [14](../01-fundamentals/14_security_fundamentals.md), [15](../01-fundamentals/15_storage_and_data_platforms.md) | 60 min | hard |
| DP-04 | [Collaborative editor: a hundred people typing into one text](DP-04_collaborative_editor_google_docs.md) | [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [08](../01-fundamentals/08_consistency_cap_and_consensus.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [12](../01-fundamentals/12_resilience_patterns.md) | 60 min | hard |
| DP-05 | [Ticket booking (Ticketmaster)](DP-05_ticket_booking_ticketmaster.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [05](../01-fundamentals/05_cdn_and_edge.md), [08](../01-fundamentals/08_consistency_cap_and_consensus.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [10](../01-fundamentals/10_api_design.md), [12](../01-fundamentals/12_resilience_patterns.md) | 60 min | medium |
| DP-06 | [Game leaderboard](DP-06_game_leaderboard.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [04](../01-fundamentals/04_caching.md), [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [16](../01-fundamentals/16_batch_and_stream_processing.md) | 50 min | medium |
| DP-07 | [Metrics and logging system](DP-07_metrics_and_logging_system.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [13](../01-fundamentals/13_observability.md), [15](../01-fundamentals/15_storage_and_data_platforms.md), [17](../01-fundamentals/17_search_systems.md) | 60 min | hard |
| DP-08 | [Food delivery](DP-08_food_delivery.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [08](../01-fundamentals/08_consistency_cap_and_consensus.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [10](../01-fundamentals/10_api_design.md) | 60 min | medium |
| DP-09 | [Online judge: run the programs of strangers](DP-09_online_judge.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [11](../01-fundamentals/11_rate_limiting.md), [14](../01-fundamentals/14_security_fundamentals.md) | 60 min | medium |
| DP-10 | [Threaded comments and votes (Reddit)](DP-10_threaded_comments_and_votes.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [04](../01-fundamentals/04_caching.md), [06](../01-fundamentals/06_databases_in_system_design.md), [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [16](../01-fundamentals/16_batch_and_stream_processing.md) | 60 min | medium |
| DP-11 | [Dating app (Tinder)](DP-11_dating_app.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [04](../01-fundamentals/04_caching.md), [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [08](../01-fundamentals/08_consistency_cap_and_consensus.md) | 60 min | medium |
| DP-12 | [Short-video feed (TikTok)](DP-12_short_video_feed.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [04](../01-fundamentals/04_caching.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [16](../01-fundamentals/16_batch_and_stream_processing.md) | 60 min | hard |
| DP-13 | [E-mail service (Gmail)](DP-13_email_service.md) | [06](../01-fundamentals/06_databases_in_system_design.md), [07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [09](../01-fundamentals/09_message_queues_and_streaming.md), [15](../01-fundamentals/15_storage_and_data_platforms.md), [17](../01-fundamentals/17_search_systems.md) | 60 min | medium |
| DP-14 | [Room booking by date (Airbnb)](DP-14_room_booking.md) | [01](../01-fundamentals/01_estimation_and_latency_numbers.md), [06](../01-fundamentals/06_databases_in_system_design.md), [08](../01-fundamentals/08_consistency_cap_and_consensus.md), [10](../01-fundamentals/10_api_design.md), [19](../01-fundamentals/19_unique_ids_and_clocks.md) | 60 min | medium |

## Low-level design problems

Tasks for the round in which you design classes and write code. Do them after lessons 01 to 03 of [low-level design](../README.md#04-low-level-design), with a clock beside you, and run your code.

| # | Problem | Combines lessons | Time | Difficulty |
|---|---|---|---|---|
| LD-01 | [Vending machine](LD-01_vending_machine.md) | low-level design [01](../04-low-level-design/01_method_and_class_diagrams.ipynb), [02](../04-low-level-design/02_patterns_in_interviews.ipynb), [03](../04-low-level-design/03_parking_lot.ipynb) | 45 min | Core |
| LD-02 | [Library](LD-02_library.md) | low-level design [01](../04-low-level-design/01_method_and_class_diagrams.ipynb), [02](../04-low-level-design/02_patterns_in_interviews.ipynb), [06](../04-low-level-design/06_ticket_booking_with_threads.ipynb) | 60 min | Core |
| LD-03 | [Text editor with undo](LD-03_text_editor.md) | low-level design [01](../04-low-level-design/01_method_and_class_diagrams.ipynb), [02](../04-low-level-design/02_patterns_in_interviews.ipynb), [07](../04-low-level-design/07_chess.ipynb) | 60 min | Core |
| LD-04 | [Snakes and ladders](LD-04_snakes_and_ladders.md) | low-level design [01](../04-low-level-design/01_method_and_class_diagrams.ipynb), [02](../04-low-level-design/02_patterns_in_interviews.ipynb), [07](../04-low-level-design/07_chess.ipynb) | 45 min | Core |
