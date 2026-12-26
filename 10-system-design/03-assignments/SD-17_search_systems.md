# SD-17 · Search on a job-ads site

**Lesson:** [17 — Search systems](../01-fundamentals/17_search_systems.md) · ~45 min · Level: Stretch · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A job-ads site has **3 million active ads**, about 4 KB of text each. There are **30 million searches per day**. A visitor types words such as "nurse part time", and adds filters: a place with a radius, a minimum salary, the type of contract, the age of the ad. Next to the results, the page shows counts such as "full time (812)". Employers create, change or close about **300,000 ads per day**. Every night, partners deliver files with 500,000 ads, which must be loaded within 30 minutes. The ads are stored in a relational database.

Targets:
- **Latency:** search results p99 under 300 ms.
- **Freshness:** a new or changed ad can be found within **10 seconds**. A closed job disappears within **30 seconds**, because applicants hate dead ads.
- **Relevance:** "nurse" also finds "nurses" and "registered nurse (RN)", but "java" does not find "javascript".
- **Availability:** if the search engine is down for an hour, the site must still be useful.

**Deliver:**
- the index: which fields, how each one is analysed, and whether it is used for text search, for filters or for sorting;
- the query for "nurse part time" within 20 km of a city, newest first among equally good ads;
- the way from the database to the index, for single changes and for the nightly files;
- the number of shards and copies, with a calculation;
- how you change the analysis of a field (for example new synonyms or another stemmer) without downtime;
- failure cases, and how you measure whether results are *good*.

**Rubric — a strong answer:**

- [ ] Calculates: 12 GB of text, 300 searches/s on average and 900/s at peak, about 3 changes/s on average, 280/s during the nightly load.
- [ ] Keeps the relational database as the source of truth; the index can be thrown away and rebuilt.
- [ ] Separates text search (scored) from filters (yes or no, not scored, cacheable), and stores fields such as contract type unanalysed.
- [ ] Chooses the analysis per field: stemming for the description, care with product names, synonyms applied to the query.
- [ ] Feeds the index from committed database changes (change data capture or an outbox), not by writing to both systems from the application; handles repeated and late messages with a version number.
- [ ] Justifies few shards by the size, and the number of copies by CPU time per search and by failures.
- [ ] Rebuilds into a new index and switches an alias, with a way back.
- [ ] Describes a fallback during an outage, and names the freshness lag as a metric.
- [ ] Measures relevance with judged queries and with user behaviour, not by looking at three examples.

**Hints**

<details><summary>Hint 1</summary>

Take one ad and write down its fields. For each field ask three questions: do people *search words* in it, do they *filter* by it, or do they *sort* by it? A title, a salary and a postcode need three different treatments.
</details>

<details><summary>Hint 2</summary>

Follow one closed job through your system: the employer clicks "close", the database commits, and then? Write a time next to each step. Which step can fail without anybody noticing?
</details>

<details><summary>Hint 3</summary>

12 GB is small for a search engine. So why do you need more than one machine? Assume that one search costs 30 ms of processor time in total, and multiply by the peak.
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Numbers.** 3 M × 4 KB = 12 GB of text; assume an index of about the same size. 30 M ÷ 10⁵ s = 300 searches/s, 900/s at peak. Changes: 3/s on average. Nightly load: 500,000 ÷ 1,800 s ≈ 280 ads/s. Reads dominate.
2. **Index.**

   | Field | Treatment | Used for |
   |---|---|---|
   | title, description | analysed: lower case, stemming; the title counts more | text search |
   | skills | analysed without stemming, so that `java` and `javascript` stay different words | text search |
   | contract type, company ID | one unanalysed term | filters, counts |
   | salary, date | numbers | filters, sorting |
   | place | geographic point | radius filter |

   Synonyms such as "RN = registered nurse" are applied to the query, so a new one does not need a new index.
3. **Query.** The words "nurse part time" are scored with BM25. Better still, "part time" is recognised and becomes a filter on the contract type. Radius, salary and age are filters. The final order combines the text score with a small bonus for recent ads. Paid positions are marked as advertising and stay separate from the score.
4. **Feeding the index.** Change data capture reads the commits of the database and writes them to a log; an indexer reads batches from it. Each document carries the version of its row, and the index refuses older versions, so repeated and late messages do no harm. Budget: capture 1 s, log and batch 2 s, refresh 1 s, so usually below 5 s. A closed job is a change like any other. In addition, the page of an ad always reads the database and shows "no longer available".
5. **Nightly files.** Load them into the database first, with a check for duplicates. The changes take the same way, but in their own lane with a speed limit, so that the changes of employers do not wait behind 500,000 imports.
6. **Shards and copies.** 12 GB fit into one shard. Three primary shards leave room for growth and shorten each search. Processor time: 900/s × 30 ms = 27 cores; with 16-core machines at 50 % load, 4 machines. Three primaries with three replicas each are 12 shard copies, three per machine: every machine holds the whole index, mostly in memory. If one fails, the other three run at about 56 %.
7. **Changing the analysis.** Create `jobs_v2`, fill it from the database while the indexer writes to both indexes, compare counts and test queries, then switch the alias `jobs` in one step. Keep `jobs_v1` for some days as the way back.
8. **Failures.** Search engine down: the site shows lists by category and place, prepared from the database, and a notice. Indexer stopped: searches work, but the lag grows, so alert when it passes 30 s. A comparison job checks a sample of ads in the database against the index every hour.
9. **Good results?** A list of a few hundred typical queries with ads judged by people, run before each change of the ranking (a metric such as NDCG). In production: the share of searches without results, without clicks, and with an application, compared in an A/B test.

Main trade-offs to mention:
- a separate search engine (fast, flexible ranking) against the full-text search of the database (one system less, no lag); with facets, synonyms and 900 searches/s the engine wins here;
- more stemming finds more ads but also wrong ones;
- a shorter refresh interval gives fresher results and costs processor time for merging.
</details>

**More practice:**

- [Elastic — paginate search results](https://www.elastic.co/docs/reference/elasticsearch/rest-apis/paginate-search-results) — explain why page 1,000 of the results is expensive, and what to offer visitors instead.
- [Hello Interview — design a post search](https://www.hellointerview.com/learn/system-design/problem-breakdowns/fb-post-search) — a search system built *without* a ready-made engine.
- [The technology behind GitHub's new code search](https://blog.github.com/engineering/architecture-optimization/the-technology-behind-githubs-new-code-search/) — a team that had to leave the general-purpose engine, and why.
