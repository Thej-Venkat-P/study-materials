# Search systems — finding the right document among millions in milliseconds

**10 · System design › Fundamentals · Lesson 17** · ~75 min · Level: Stretch · Prerequisites: [databases in system design](06_databases_in_system_design.md), [message queues](09_message_queues_and_streaming.md) · updated: 2026-12-26

> **Assignment:** [SD-17 · Search on a job-ads site](../03-assignments/SD-17_search_systems.md).

## What you'll learn

- Build an **inverted index** by hand, and explain why it is so much faster than reading the texts.
- Follow a text through **analysis** (tokens, stems, synonyms), and predict which queries will find it.
- Separate **relevance** (how good is this result?) from **filters** (is it allowed at all?).
- Explain shards, replicas, segments and **refresh** in Elasticsearch and OpenSearch, and calculate a cluster size.
- Keep the index in sync with the database, and rebuild it without downtime.
- Say when a search engine is the wrong choice.
- Place typeahead, vector search and hybrid search on the map.

## Big picture

You have a cookbook of 800 pages and look for recipes with lentils. You can read all pages, or you can open the **index** at the end of the book: *lentils: 41, 187, 502*. Somebody has prepared this list once, and now every question takes seconds. A search engine is this index, for millions of documents and all words.

Our running example is a **recipe site**: 5 million recipes of about 3 KB, so 15 GB of text, and 40 million searches per day. That is 400 searches per second on average and **1,200 at peak**. Why not simply ask the database?

```sql
SELECT id, title FROM recipes WHERE body LIKE '%tomato soup%';
```

An ordinary database index is sorted by the *beginning* of a value, so it cannot help with a word in the middle of a text. The database must read all 15 GB. Even at 1 GB per second that takes 15 seconds, for one search. The query also misses "soup with tomatoes", and it cannot say which result is the best.

GitHub did this calculation for source code. Searching 115 TB by reading would [keep 2,048 processor cores busy for about 96 seconds](https://blog.github.com/engineering/architecture-optimization/the-technology-behind-githubs-new-code-search/), for a single query (2023). Their answer is also an index.

| Question | Structure that answers it |
|---|---|
| "the recipe with ID 4711", "recipes from May" | B-tree index of a database |
| "recipes about tomato soup, best first" | **inverted index** (this lesson) |
| "something warm for a cold evening" (no common words) | vector index (section 7) |

## 1. The inverted index, step by step

Take four tiny recipes:

| ID | Text |
|---|---|
| 1 | Quick tomato soup |
| 2 | Lentil soup with tomato, carrot and celery |
| 3 | Roasted tomatoes with garlic |
| 4 | Lentil salad |

**Step 1:** cut each text into words, and bring them into a common form (small letters, "tomatoes" → "tomato"; section 2 explains this). **Step 2:** turn the table around. Instead of "document → words" we store "word → documents":

| Term | Postings: document (positions) |
|---|---|
| carrot | 2 (5) |
| celery | 2 (7) |
| garlic | 3 (4) |
| lentil | 2 (1), 4 (1) |
| quick | 1 (1) |
| roast | 3 (1) |
| salad | 4 (2) |
| **soup** | **1 (3), 2 (2)** |
| **tomato** | **1 (2), 2 (4), 3 (2)** |

The sorted list of all terms is the **term dictionary**. The list behind a term is its **postings list**. The numbers in brackets are the positions of the word in the text.

**Step 3:** answer the query `tomato soup`.

```mermaid
flowchart TD
    Q["Query: tomato soup"] --> D["Look up both terms<br/>in the dictionary"]
    D --> P1["tomato: 1, 2, 3"]
    D --> P2["soup: 1, 2"]
    P1 --> I["Walk through both sorted lists<br/>common documents: 1, 2"]
    P2 --> I
    I --> S["Score the documents"]
    S --> R["Result: 1, then 2"]
```

*Reading the diagram:* no text was read. The engine looked up two terms and compared two short lists. Because the lists are sorted by document ID, one walk through both is enough, like merging two sorted piles of cards.

- **Phrase:** for `"tomato soup"` in quotes the engine also compares positions: *soup* must stand directly after *tomato*. Only recipe 1 has this (positions 2 and 3).
- **Cost:** the work depends on the length of the postings lists, not on the size of the collection. A rare word such as "tamarind" is almost free. A word that occurs in half of all recipes is expensive, and says little.
- **Size:** the lists are stored compressed. Instead of `3, 7, 8, 1005, 1009` an engine stores the gaps `3, 4, 1, 997, 4`; small numbers need fewer bits.

The price of all this is paid when writing: one new recipe with 200 different words changes 200 lists. The write path in section 5 is built around this problem.

## 2. Analysis: from text to terms

The query and the text meet only if they produce *exactly the same* term. **Analysis** is the small pipeline that makes the terms. The same pipeline runs for documents and for queries.

```mermaid
flowchart LR
    A["Text<br/>The Roasted TOMATOES!"] --> B["Tokeniser<br/>The / Roasted / TOMATOES"]
    B --> C["Lower case<br/>the / roasted / tomatoes"]
    C --> D["Stop words<br/>roasted / tomatoes"]
    D --> E["Stemmer<br/>roast / tomato"]
```

- **Tokeniser:** cuts the text into tokens, mostly at spaces and punctuation. This fails for languages without spaces (Chinese, Japanese) and is not enough for long compound words (German *Tomatensuppe* contains *Suppe*). Each language needs its own analyser.
- **Stop words:** very common words such as "the" may be removed. Many systems keep them: ranking gives them almost no weight anyway, and "to be or not to be" consists of nothing else.
- **Stemmer:** cuts words to a common stem by rules. The stem need not be a real word: "recipes" and "recipe" both become "recip".
- **Synonyms:** "aubergine" and "eggplant" are the same thing. Expand the *query* to `aubergine OR eggplant`, not the documents: [Elastic recommends this](https://www.elastic.co/docs/solutions/search/full-text/search-with-synonyms), because a new synonym then works without rebuilding the index.

Each step changes the balance between two goals. **Recall:** which share of the good recipes did we find? **Precision:** which share of the results is good? More stemming and more synonyms raise recall and lower precision. A stemmer that turns "organic" and "organ" into the same stem gives strange results in a cookbook.

**Not every field is a text.** A recipe has a title (text), a cooking time (number), a diet such as `vegan` (one fixed value) and an author ID. Fixed values are stored as *one* unanalysed term (type `keyword` in Elasticsearch, in contrast to `text`). The most common beginner's bug in search is a filter on an analysed field: the filter looks for `Gluten-Free`, but the index contains `gluten` and `free`.

## 3. Relevance and filters

**Relevance** orders the results. The standard formula is **BM25**. For each query term it combines three ideas: a *rare* term counts more, *more occurrences* in a document count more (but each further one adds less), and in a *short* document an occurrence counts more. For our example (usual parameters, "with" and "and" not counted):

| Recipe | "tomato" (in 3 of 4) | "soup" (in 2 of 4) | Score |
|---|---|---|---|
| 1 — Quick tomato soup | 0.368 | 0.716 | **1.084** |
| 2 — Lentil soup with tomato, carrot and celery | 0.292 | 0.568 | **0.860** |
| 3 — Roasted tomatoes with garlic | 0.368 | 0 | 0.368 |

"Soup" is rarer than "tomato", so it is worth more. Recipe 1 wins against recipe 2 because it is shorter. Recipe 3 appears only if one matching word is enough (*OR*); with *AND* it is gone. The formula, its parameters and an implementation from scratch are in the [BM25 lesson](../../07-gen-ai/06-rag/04_sparse_retrieval_bm25.ipynb).

Text relevance alone is not enough. A good recipe page also uses the rating, the number of cooks and the season. Usually this happens in **two phases**: BM25 quickly finds the best few hundred candidates, then a more expensive formula or a machine-learning model sorts only these again.

**Filters** are different. "Vegan, below 30 minutes" is a yes-or-no question. A recipe with meat is not "a bit less relevant", it is wrong.

| | Query part (scored) | Filter part |
|---|---|---|
| question | *how well* does it match? | does it match, yes or no? |
| example | words in title and text | diet, cooking time, language, access rights |
| cost | a calculation for each hit | cheap, and [often cached](https://www.elastic.co/docs/reference/query-languages/query-dsl/query-filter-context) |

```json
{ "query": { "bool": {
    "must":   [ { "match": { "body": "tomato soup" } } ],
    "filter": [ { "term":  { "diet": "vegan" } },
                { "range": { "minutes": { "lte": 30 } } } ] } } }
```

A design rule follows: everything a user can *tick* is a filter; everything a user *types* is scored. **Access rights are always a filter inside the engine.** If the application removes forbidden results afterwards, pages have holes, and the counts betray that secret documents exist.

## 4. Shards and replicas

One index can outgrow one machine. Elasticsearch and OpenSearch (both built on the library **Lucene**) split it into **shards**. Each shard is a complete small inverted index over a part of the documents. A document belongs to the shard `hash(document ID) mod number of shards`. Each **primary shard** can have copies, the **replicas**, on other machines.

The recipes are divided by ID and not by word. So every shard can contain a good tomato soup, and a search has to ask *all* shards:

```mermaid
flowchart TD
    U["Search: tomato soup, top 10"] --> C["Coordinating node"]
    C --> S1["Shard 1<br/>its own top 10"]
    C --> S2["Shard 2<br/>its own top 10"]
    C --> S3["Shard 3<br/>its own top 10"]
    S1 --> M["Merge 30 candidates<br/>keep the best 10"]
    S2 --> M
    S3 --> M
    M --> F["Fetch the 10 texts<br/>from their shards"]
```

*Reading the diagram:* this pattern is called **scatter-gather**. First each shard returns only IDs and scores, then the texts of the ten winners are fetched.

Three consequences for your design:

1. **The slowest shard decides.** If each shard is slow in 1 % of the cases, a search over 3 shards is slow in 3 % of the cases, over 100 shards in 63 %. Many small shards make a search slower, not faster.
2. **The number of primary shards is [fixed when the index is created](https://www.elastic.co/docs/deploy-manage/distributed-architecture/clusters-nodes-shards),** because the formula above depends on it. Changing it means building a new index (section 6). The number of replicas can change at any time.
3. **Deep pages are expensive.** For page 1,000 with ten results each, *every* shard must collect its best 10,000 hits, and three shards send 30,000 for ten results. Elasticsearch [stops at 10,000 by default](https://www.elastic.co/docs/reference/elasticsearch/rest-apis/paginate-search-results). Offer "next page" from the last seen result instead, like the cursor in [lesson 10](10_api_design.md).

**How large is our cluster?** Elastic advises [between 10 and 50 GB per shard](https://www.elastic.co/docs/deploy-manage/production-guidance/optimize-performance/size-shards). Let us assume that the index is about as large as the text.

| Step | Calculation | Result |
|---|---|---|
| primary shards | 15 GB would fit into one; 3 leave room for ten times the data | 5 GB each |
| processor time per search | 3 shards × 8 ms (measure this!) | 24 ms |
| cores at peak | 1,200/s × 0.024 s | about 29 |
| machines | 16 cores each, at most half busy: 29 ÷ 8 | **4** |
| copies | 4 machines × 3 shards = 12, so each primary gets 3 replicas | every machine holds the whole index |

So the *shards* follow from the amount of data, and the *replicas* from the number of searches and from the failures you want to survive. The 15 GB also fit into the memory of each machine, so most searches never touch a disk. That is often the most useful number of the whole calculation.

## 5. Segments and refresh: why new documents appear late

Changing 200 compressed lists for each new recipe would be slow. Lucene avoids it with a simple rule: **files are never changed.** New documents are collected in memory and written as a new small index, a **segment**. A search asks all segments and merges the answers.

```mermaid
flowchart LR
    W["New recipe"] --> B["Buffer in memory<br/>not searchable"]
    W --> T["Transaction log<br/>safe on disk"]
    B -->|"refresh, every 1 s"| S["New small segment<br/>searchable"]
    S -->|"merge, in the background"| L["Fewer, larger segments"]
```

- **Refresh** turns the buffer into a searchable segment. By default this happens every second, for indexes that [had a search in the last 30 seconds](https://www.elastic.co/docs/manage-data/data-store/near-real-time-search). So search is **near real time**: a document is safe at once, but you find it up to a second later. This is the classic surprise in tests: "I saved it, and the search does not find it."
- **The transaction log** (translog) protects the documents that are only in memory. By default it is written to disk before the client gets the confirmation.
- **Delete and update:** a segment never changes, so a deleted document is only *marked* and hidden. An update is a new document plus a mark on the old one. The space comes back when segments are merged.
- **Merging** costs disk and processor time. If you load millions of documents, set the refresh interval to 30 seconds or switch refresh off, and switch it on again afterwards. Fewer tiny segments mean less merging. (Storage engines with an LSM tree work in a similar way.)

## 6. Keeping the index in sync

The search index is a **derived copy**. The database stays the source of truth, because it has transactions and constraints. How do changes get into the index?

The tempting way is the **dual write**: the application writes to the database, and then to the index. If the application crashes in between, or the engine is down for a moment, the two differ *for ever*, and nobody notices. Two parallel changes can also arrive in a different order in each system.

The reliable way uses the changes that the database has committed:

```mermaid
flowchart LR
    A["Recipe service"] --> D[("Database<br/>source of truth")]
    D -->|"committed changes"| K["Change log<br/>outbox or CDC"]
    K --> X["Indexer<br/>batches, retries"]
    X --> V[("recipes_v7")]
    AL["Alias: recipes"] --> V
    AL -. "switch when ready" .-> N[("recipes_v8")]
    D -->|"full rebuild"| N
```

*Reading the diagram:* the upper row is the daily business. **Change data capture** (CDC) or an outbox table delivers each committed change to a log ([lesson 09](09_message_queues_and_streaming.md)), and an indexer writes it in batches. If the engine is down for an hour, the changes wait in the log. The lower right part is the rebuild.

Three rules make it robust:

- **Use a version.** Messages can be repeated or late. Send the version of the database row with each document, and let the engine refuse older ones (`version_type=external` in Elasticsearch). A deletion needs a version too, otherwise a late update brings the recipe back to life. (Elasticsearch remembers the version of a deleted document [only for 60 seconds](https://www.elastic.co/docs/reference/elasticsearch/index-settings/index-modules) by default, so mark a recipe as deleted first, and remove it later.)
- **Be able to rebuild.** A new stemmer changes the *terms*, so all documents must be analysed again. Build `recipes_v8` next to `recipes_v7`, let the indexer write to both, compare them, and then point the **alias** `recipes` to the new one in one step. At an assumed 5,000 documents per second, 5 million recipes take about 17 minutes. Practise this, because it is also the repair after a disaster.
- **Measure the gap.** Watch the age of the oldest change that is not indexed yet. Once per hour, compare a sample of rows with the index.

The page of a recipe itself always reads the database, so an old search result does little harm.

## 7. Typeahead, vectors and hybrid search

**Typeahead** suggests while the visitor types: `tom` → *tomato soup, tomato salad*. The answer must arrive within about 100 ms, *for every key press*. So we do not search the recipes. We search a small list of popular queries that is prepared in advance: a sorted list or a [trie](../../08-dsa/17_tries.ipynb) with the best suggestions for each beginning, held in memory. Inside a search engine, the same effect comes from **edge n-grams**: index `t`, `to`, `tom` … as terms, so that a beginning becomes a normal lookup. Typing mistakes are handled with the **edit distance**: `tomatto` is one deletion away from `tomato`. [Case study 08](../02-case-studies/08_search_autocomplete.md) designs a complete autocomplete service.

**Vector search** finds documents with a similar *meaning*. A model turns each text into a list of numbers (an **embedding**), so that similar texts get nearby points. The query becomes a point too, and an approximate index finds the nearest neighbours. "Something warm for a cold evening" can now find lentil soup, without one common word. The weakness is the opposite case: product codes, names and rare words, where the exact word matters.

**Hybrid search** runs both and merges the two lists. Their scores cannot be compared, so the usual method uses only the *ranks*. With **reciprocal rank fusion** each list gives a document `1 ÷ (60 + rank)` points (60 is [the default in Elasticsearch](https://www.elastic.co/docs/reference/elasticsearch/rest-apis/reciprocal-rank-fusion)):

| Recipe | Rank in BM25 | Rank in vectors | Points |
|---|---|---|---|
| B | 3 | 2 | 1/63 + 1/62 = **0.0320** |
| A | 1 | 8 | 1/61 + 1/68 = **0.0311** |
| C | not found | 1 | 1/61 = 0.0164 |

B wins because *both* methods like it. The Gen AI track explains [vector indexes](../../07-gen-ai/06-rag/03_vector_search_and_ann.ipynb) and [hybrid search](../../07-gen-ai/06-rag/05_hybrid_search_and_fusion.ipynb) in depth. You need them when people describe what they want in their own words. The price: each document needs a pass through the model, and the vectors take memory. A vector of 768 numbers with 4 bytes each is about 3 KB, as much as one of our recipes.

## 8. Do you need a search engine at all?

| Option | Choose it when | Limits |
|---|---|---|
| `LIKE` in the database | a few thousand rows, an internal tool | reads everything, no ranking |
| **full-text search of the database** ([PostgreSQL](https://www.postgresql.org/docs/current/textsearch.html), MySQL, SQLite) | up to a few million documents, simple ranking; you value one system and no delay | fewer languages, weaker ranking, shares its processors with the transactions |
| **search engine** (Elasticsearch, OpenSearch, Solr) | ranking, facets, synonyms, many searches | a second system with a delay, a pipeline and its own experts |
| hosted search service | a small team, search is important but not your business | price per search, less control |

*Start with the database.* It needs no pipeline, and a change is visible in the same transaction. Move when you can name the missing feature or the measured load. For our recipe site it is the load (1,200 searches per second would compete with the normal database work) and the ranking.

**Elasticsearch or OpenSearch?** They are close relatives: Amazon started OpenSearch in 2021 from Elasticsearch 7.10. As of December 2026, OpenSearch has the Apache 2.0 licence and [has belonged to the Linux Foundation since 2024](https://www.linuxfoundation.org/press/linux-foundation-announces-opensearch-software-foundation-to-foster-open-collaboration-in-search-and-analytics). Elasticsearch added the open-source licence AGPL [in 2024](https://www.elastic.co/blog/elasticsearch-is-open-source-again), next to its own licences. For a design it makes no difference.

## Visualize it

How old can a search result be? Follow one changed recipe:

```mermaid
sequenceDiagram
    participant A as Author
    participant D as Database
    participant L as Change log
    participant X as Indexer
    participant E as Search engine
    A->>D: change the title
    D-->>A: saved, time 0 s
    D->>L: committed change, after 0.2 s
    L->>X: read a batch, after 0.7 s
    X->>E: write with version 18, after 0.8 s
    Note over E: safe, but not searchable yet
    E->>E: refresh, after 1.8 s at the latest
    Note over E: now the new title is found
```

*Reading the diagram:* the times are assumptions for a healthy system. Under two seconds is typical, but there is no guarantee: if the indexer stands still, the last step may come hours later. So promise "usually within a few seconds", and alert on the delay. If the author must see the change at once, show the author's *own* recipes from the database, not from the search.

## Common mistakes

- **Using the search index as the main database.** It has no transactions over several documents, and you lose the ability to rebuild it. → Keep the source of truth elsewhere.
- **Dual writes from the application.** The two systems drift apart in silence. → Outbox or CDC, plus a comparison job.
- **Different analysis for documents and queries.** The document has `tomato`, the query looks for `tomatoes`: no hits. → Test the analyser with real words.
- **Filtering on analysed fields.** → Store fixed values as `keyword`.
- **Too many shards "for the future".** Every search asks all of them. → 10 to 50 GB per shard, and practise the rebuild.
- **Searching directly after writing** and calling the empty result a bug. → Wait for the refresh, or read by ID from the database.
- **Adding vectors because they are modern.** → First look at the searches without results; often synonyms solve most of them.

## Interview corner

**Q1. What is an inverted index, and why is it fast?**

<details><summary>Answer</summary>

It maps each term to the sorted list of documents that contain it, often with the frequency and the positions. A query looks up its terms and intersects or merges their lists. The work depends on the length of these lists, not on the number or size of all documents. The price is paid when writing: the text must be analysed, and one document changes many lists. That is why engines write new small segments and merge them later.
</details>

**Q2. A user saves a document, searches for it at once and does not find it. Why, and what do you do?**

<details><summary>Answer</summary>

There are two delays: the pipeline from the database to the engine, and the refresh interval, normally one second. Three solutions: accept it and say so; answer the user's own recent items from the database; or let the write wait for the next refresh (`refresh=wait_for`). I would not force a refresh after every write, because it creates many tiny segments and slows the whole cluster down.
</details>

**Q3. How do you choose the number of shards and replicas?**

<details><summary>Answer</summary>

Shards from the amount of data: expected size ÷ about 30 GB, because 10 to 50 GB per shard is a good range. As few as possible, since every search visits all shards. Replicas from the load and from failures: at least one, so that a machine may fail, and more if the processors are busy with searches. Then a load test with real queries.
</details>

**Q4. Your index must use a new language analyser. How do you do this without downtime?**

<details><summary>Answer</summary>

The stored terms change, so all documents must be indexed again. I create a new index with the new analyser, start to write changes to both, fill the new one from the database, and use versions so that the bulk load cannot overwrite newer changes. Then I compare counts and test queries, send a small share of the searches to the new index, and switch the alias. The old index stays for some days as the way back.
</details>

**Q5. Results are fast but bad. How do you improve them systematically?**

<details><summary>Answer</summary>

First measure. Offline: collect a few hundred frequent and difficult queries, let people judge the results, and calculate a metric such as NDCG. Online: the share of searches without results, without clicks, and followed by a new search. Then work from the cheap to the expensive: errors in the analysis, synonyms, weights for title and text, signals such as rating and age, then a learned ranking of the top candidates, and hybrid search for descriptive queries. Test every change offline first, then in an A/B test.
</details>

**Q6. Why not partition by term, so that a search asks only the shards of its words?**

<details><summary>Answer</summary>

It sounds better, since a query with two words would touch only two shards. But then one new document writes to very many shards, long postings lists must travel over the network to be intersected, and frequent words create hot shards. Partitioning by document keeps writes local and spreads the load evenly; the price is that each search asks all shards. Nearly all common engines partition by document.
</details>

## Exercises

### Exercise 1 — build the index (easy)

Build the inverted index (without positions) for: (1) "Pumpkin soup", (2) "Spicy pumpkin curry", (3) "Curry soup with rice". Remove "with". Which documents match `pumpkin AND curry`, and which `pumpkin OR rice`? Which term has the highest weight in BM25?

<details><summary>Solution</summary>

| Term | Documents |
|---|---|
| curry | 2, 3 |
| pumpkin | 1, 2 |
| rice | 3 |
| soup | 1, 3 |
| spicy | 2 |

- `pumpkin AND curry`: the lists 1, 2 and 2, 3 share document **2**.
- `pumpkin OR rice`: the union **1, 2, 3**.
- *rice* and *spicy* occur in only one document each, so they are the rarest terms and get the highest weight.
</details>

### Exercise 2 — why is it not found? (medium)

The analyser of the recipe site uses lower case and English stemming. Explain each problem and propose a repair: (a) a search for `courgette` misses recipes with "zucchini"; (b) the filter `diet = "Dairy-Free"` returns nothing, although such recipes exist; (c) a search for `creme brulee` misses "Crème brûlée"; (d) a search for `pasta` shows a recipe that says "serve without pasta" at the top.

<details><summary>Solution</summary>

- **(a)** Different words, same meaning. Add a synonym pair, applied to the query.
- **(b)** The field was analysed as text, so the index contains `dairy` and `free`, but the filter looks for one term `Dairy-Free`. Store the diet as `keyword` and rebuild the index.
- **(c)** Accents. Add a step that folds accents (`è` → `e`) for documents *and* queries, and rebuild the index.
- **(d)** An inverted index does not understand negation. Small repairs: give the title and the list of ingredients more weight than the instructions. A learned ranking or vectors may help, but even they often fail with "without". Structured data is better: a field `ingredients` that contains only what is really in the dish.
</details>

### Exercise 3 — size the cluster (medium)

A news archive has 80 million articles of 5 KB. There are 10 million searches per day. One search costs 10 ms of processor time per shard. Choose the number of primary shards (index size = text size, 40 GB per shard) and calculate the cores at peak. What is unusual compared with the recipe site, and what could you change?

<details><summary>Solution</summary>

- Text: 80 M × 5 KB = **400 GB**, so **10 primary shards** of 40 GB.
- Searches: 10 M ÷ 10⁵ = 100/s on average, 300/s at peak.
- Processor time: 10 shards × 10 ms = 100 ms per search, so 300 × 0.1 = **30 cores** at peak. With one replica we have 20 shards and 800 GB in total. Four machines with 16 cores would be 47 % busy; each would hold 200 GB, which does not fit into an ordinary memory, so fast SSDs matter.
- **Unusual:** a quarter of the searches of the recipe site, but the same processor power, because each search visits ten shards instead of three.
- **Change:** most searches in a news archive want recent articles. Make one index per year and ask the old ones only if the date filter includes them. A search in "the last 12 months" then touches one or two shards. Old years can live on cheaper machines.
</details>

### Exercise 4 — the index is wrong (hard)

On Monday support reports: some recipes that were deleted weeks ago still appear in the search, and a few new ones are missing. The application writes to the database and then to the search engine. Explain how both errors can happen. Repair the current state, and then the design.

<details><summary>Solution</summary>

**Causes.** The dual write. *Missing:* the database write succeeded, the write to the engine failed (timeout, restart, crash in between), and nobody repeated it. *Deleted but visible:* the same for the deletion, or an old update was repeated *after* the deletion and created the document again.

**Repair now.** Rebuild: create a new index from the database, compare the number of documents, switch the alias. That repairs both errors at once, including those nobody has reported. Until then, the result page can check the ten shown IDs in the database and hide deleted ones.

**Repair the design.**
1. The application writes only to the database, in the same transaction also to an outbox table (or CDC reads the database log).
2. An indexer reads the changes in order and repeats failures until they succeed. Messages that fail for ever go to a separate queue with an alarm.
3. Each write carries the row's version. Deletions are kept as "deleted, version 19" for some days, so that a late update with version 18 is refused.
4. A nightly job compares IDs and versions of a sample, and reports differences. The number must be zero; if it is not, there is another bug.
</details>

## Recap

- An inverted index maps terms to sorted lists of documents. Queries work on short lists, not on texts.
- Analysis decides what can be found: documents and queries must produce the same terms.
- What people type is scored (BM25 plus other signals); what they tick is a filter.
- Shards follow from the amount of data, replicas from the load and from failures. Every search asks all shards.
- Segments never change. A refresh makes new documents visible, normally within a second.
- The index is a derived copy: feed it from committed changes, use versions, and be able to rebuild it behind an alias.
- Start with the full-text search of your database, and move when you can name the reason.

## Go deeper

- [Search Engines: Information Retrieval in Practice (Croft, Metzler, Strohman)](https://ciir.cs.umass.edu/irbook/) — a full textbook, free online: text processing, indexes, ranking and evaluation.
- [Elasticsearch from the bottom up](https://www.elastic.co/blog/found-elasticsearch-from-the-bottom-up) — how segments, merges and searches work inside Lucene.
- [Elastic — size your shards](https://www.elastic.co/docs/deploy-manage/production-guidance/optimize-performance/size-shards) — the official advice behind section 4.
- [Elastic — near real-time search](https://www.elastic.co/docs/manage-data/data-store/near-real-time-search) — refresh and segments in one short page.
- [The technology behind GitHub's new code search](https://blog.github.com/engineering/architecture-optimization/the-technology-behind-githubs-new-code-search/) — when a general engine does not fit: an own index for 15.5 billion documents.
- [PostgreSQL — full text search](https://www.postgresql.org/docs/current/textsearch.html) — how far you get without a second system.

**Next:** [lesson 18 — Microservices and architecture patterns](18_microservices_and_architecture_patterns.md).
