<!-- kb_id: sd-root | version: 6.0 -->
# 08 — System Design

**Audience:** interview-ready distributed system design  
**Main medium:** `lessons/<module>/lesson.ipynb`  
**Status:** Top-level subject (promoted from Core CS)

## How this curriculum was designed

Building-block order used in FAANG-style SD interviews, then case studies:

- Method → capacity → LB → cache → CDN → stores → sharding → CAP → queues → rate limit → resilience  
- Cases: URL shortener, rate limiter service, **Netflix-like streaming**, feed/chat  
- Anchors: AWS ALB/NLB/CloudFront/S3/Dynamo mental models; Netflix Open Connect / EVCache-style ideas

## Curriculum map

| # | Module | Focus | Est. |
|---|--------|-------|------|
| 01 | [interview method](lessons/01_interview_method/) | Rubric loop | 60–75m |
| 02 | [capacity](lessons/02_capacity_estimation/) | QPS / storage math | 60–75m |
| 03 | [load balancing](lessons/03_load_balancing/) | L4/L7, AWS ALB/NLB | 75–90m |
| 04 | [caching](lessons/04_caching/) | cache-aside, stampede | 90–120m |
| 05 | [CDN & edge](lessons/05_cdn_edge/) | Open Connect / CloudFront | 60–75m |
| 06 | [data stores](lessons/06_data_stores/) | SQL/NoSQL/S3 picks | 75–90m |
| 07 | [replication & sharding](lessons/07_replication_sharding/) | consistent hashing | 90–120m |
| 08 | [consistency & CAP](lessons/08_consistency_cap/) | CP vs AP product language | 60–75m |
| 09 | [queues & streaming](lessons/09_queues_streaming/) | Kafka/SQS ideas | 75–90m |
| 10 | [rate limiting](lessons/10_rate_limiting/) | token bucket | 75–90m |
| 11 | [availability patterns](lessons/11_availability_patterns/) | circuit breaker | 60–75m |
| 12 | [case: URL shortener](lessons/12_case_url_shortener/) | end-to-end + code | 90–120m |
| 13 | [case: rate limiter svc](lessons/13_case_rate_limiter_service/) | service design | 75–90m |
| 14 | [case: Netflix-like](lessons/14_case_netflix_streaming/) | streaming architecture | 120–150m |
| 15 | [case: feed & chat](lessons/15_case_feed_and_chat/) | fan-out, websockets | 90–120m |

Interview bank: [`interview/questions.md`](interview/questions.md)

## Outcomes

1. Run a structured SD interview without freezing  
2. Justify LB/cache/CDN/shard/CAP choices with tradeoffs  
3. Walk Netflix-like and social feed designs with diagrams  
