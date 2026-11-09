<!-- kb_id: ds-extract-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Data Extraction

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for Data Extraction.

### Q1. CSV vs Parquet?
**Level:** Basic  
**Tags:** files

**Terms to know:**
- **Parquet:** Columnar compressed file format for analytics.

**Answer:**
CSV is texty and slow at scale. Parquet stores columns compressed with types—faster scans for analytics.

**Example:**
50GB events daily → Parquet.

**Self-check:** When is CSV still fine?

### Q2. What is pagination?
**Level:** Basic  
**Tags:** api

**Terms to know:**
- **Pagination:** Returning results in pages instead of one huge response.

**Answer:**
APIs limit page size. Offset is simple but slow deep in; cursors are more stable.

**Example:**
GET /items?cursor=abc&limit=100

**Self-check:** Why can offset pagination skip/duplicate rows?

### Q3. Rate limiting?
**Level:** Intermediate  
**Tags:** api

**Terms to know:**
- **Rate limit:** Max requests per time window.

**Answer:**
Servers protect capacity. Clients should backoff (sleep + retry) and respect 429.

**Example:**
Retry-After header

**Self-check:** What is exponential backoff?

### Q4. Pushdown meaning?
**Level:** Intermediate  
**Tags:** sql

**Terms to know:**
- **Pushdown:** Doing filters/aggregations in the database instead of in Python.

**Answer:**
Less data transfer, uses DB indexes/engines. Prefer WHERE in SQL over loading all rows to pandas.

**Example:**
SELECT ... WHERE date >= ...

**Self-check:** When must you process in Python anyway?

### Q5. JSONL use case?
**Level:** Basic  
**Tags:** files

**Terms to know:**
- **JSONL:** One JSON object per line.

**Answer:**
Great for streaming/append-only event logs; easier to split than one giant JSON array.

**Example:**
each line a click event

**Self-check:** How do you read JSONL in pandas?

### Q6. Auth for APIs?
**Level:** Intermediate  
**Tags:** security

**Terms to know:**
- **Bearer token:** Auth header carrying an access token.

**Answer:**
Common patterns: API keys, OAuth2 bearer tokens. Never commit secrets; use env vars.

**Example:**
Authorization: Bearer <token>

**Self-check:** Where store keys locally?

### Q7. Idempotent extraction jobs?
**Level:** Advanced  
**Tags:** etl

**Terms to know:**
- **Idempotent:** Running twice yields same result without duplicating data.

**Answer:**
Use upserts, partition overwrites, or watermark tracking so retries don't double-count.

**Example:**
DELETE partition then write

**Self-check:** How track high-water marks?

### Q8. Schema evolution?
**Level:** Advanced  
**Tags:** schema

**Terms to know:**
- **Schema evolution:** Fields added/removed/changed over time.

**Answer:**
New API fields appear; types change. Use tolerant parsers, versioned schemas, data contracts.

**Example:**
optional new field 'discount'

**Self-check:** What breaks a strict Parquet schema?

### Q9. Warehouse vs OLTP for extraction?
**Level:** Intermediate  
**Tags:** architecture

**Terms to know:**
- **OLTP:** Transactional app DB.
- **Warehouse:** Analytical store.

**Answer:**
Don't heavy-scan production OLTP for big analytics—use replicas/warehouses/CDC.

**Example:**
BigQuery for daily aggregates

**Self-check:** What is CDC briefly?

### Q10. Ethical scraping?
**Level:** Intermediate  
**Tags:** ethics

**Terms to know:**
- **robots.txt:** Site guidance for crawlers.
- **ToS:** Terms of Service.

**Answer:**
Prefer official APIs. Respect ToS/robots, rate limits, privacy laws.

**Example:**
official partner API

**Self-check:** When is scraping a bad idea?

