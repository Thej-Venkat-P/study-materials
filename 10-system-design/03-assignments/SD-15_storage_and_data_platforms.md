# SD-15 · One data platform for a supermarket chain

**Lesson:** [15 — Storage and data platforms](../01-fundamentals/15_storage_and_data_platforms.md) · ~60 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A supermarket chain has **800 stores**. Its data lives in many places: each store has a small database for its tills, the head office has an ERP system for purchasing, the loyalty card runs in a cloud service, and store managers send photos of shelves by e-mail. Reports are spreadsheets that contradict each other. Design one data platform.

| Source | Volume |
|---|---|
| Tills | 2 million receipts per day with 20 lines each, 100 bytes per line |
| Loyalty card | 5 million customers; a quarter of the receipts carry a card number |
| ERP | products, prices, suppliers; about 100,000 changes per day |
| Shelf photos | 50 per store and day, 3 MB each |

Who needs what:
- **Management:** yesterday's sales per store and product group at **07:00**, always with the same numbers.
- **Store managers:** the stock of their own store, at most **15 minutes** old.
- **Data scientists:** three years of receipt lines for demand forecasts.
- **Auditors:** receipts of the last **10 years**, unchanged.
- **Customers:** when somebody cancels the loyalty card, their personal data must be gone within 30 days.

**Deliver:**
- the estimate: rows, bytes per day, per year, for ten years, before and after compression;
- which storage type for which data, and why;
- a diagram from the sources to the users;
- the table layout for receipt lines: format, partitioning, sorting, file size;
- how the 07:00 report stays correct when 30 stores deliver late;
- how the 15-minute stock is served;
- access rules, deletion of personal data, retention;
- the three biggest cost drivers and what you do about them.

**Rubric — a strong answer:**

- [ ] Computes the volume (40 million lines and 4 GB per day, 1.5 TB per year, 15 TB in ten years) and concludes that this is a **medium-sized** problem: no hundred-node cluster.
- [ ] Puts photos into object storage with signed upload URLs, and only their keys and metadata into a table.
- [ ] Separates OLTP from OLAP: no report runs on the till databases.
- [ ] Stores receipt lines in a columnar format with an open table format, or in a warehouse, and gives a reason for the choice.
- [ ] Chooses partitions by size: a day is only about 0.8 GB compressed, so month (or day plus compaction) is defended, and "store and day" is rejected.
- [ ] Compacts the small files that 800 stores produce every 15 minutes.
- [ ] Makes loads repeatable (a second run changes nothing) and marks a day as complete or incomplete in the report.
- [ ] Separates personal data from receipts, so that deleting a customer doesn't touch ten years of receipts.
- [ ] Defines "net sales" once, in one tested place.

**Hints**

<details><summary>Hint 1</summary>

800 stores × 96 deliveries per day is how many files, and how big is each one? What does a query over one year have to open?
</details>

<details><summary>Hint 2</summary>

Must the receipt line know the customer's name? What if it only knows a random number, and one small table connects this number to the person?
</details>

<details><summary>Hint 3</summary>

The stock of a single store is one row per product: "store 217, product 9: 14 pieces". Is this a question for a columnar table or for a key lookup?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Estimate.** 2 M × 20 = 40 M lines per day × 100 bytes = **4 GB per day**, 1.46 TB per year, 14.6 TB in ten years. In Parquet with a compression of 5:1 (assumed): 0.8 GB per day and 2.9 TB for ten years. Average 400 lines per second, 1,200 at peak. Photos: 800 × 50 × 3 MB = 120 GB per day, **44 TB per year**. So the photos, not the receipts, are the storage problem.
2. **Storage types.** Tills keep their relational databases (on block storage). Photos and raw deliveries go to object storage. Analytics uses tables in an open format on the same object storage; a managed warehouse is an equally good answer for a team of three people.
3. **Flow.** Tills → every 15 minutes a file or a stream of changes → raw zone (unchanged, append-only) → cleaned tables (types checked, duplicates removed by receipt ID and line number) → business tables (sales per store, product and day) → reports, forecasts. ERP and loyalty data arrive through change data capture.
4. **Receipt lines.** Partition by **month** of the sale: about 24 GB per partition, 120 partitions in ten years. Sort by store and product inside, so that file statistics skip most of the files. Target file size 256 to 512 MB. "Store and day" would give 800 × 3,650 = 2.9 million partitions of about 1 MB.
5. **Small files.** 800 × 96 = 76,800 files per day of about 10 KB. Collect them in the raw zone, write to the table once per interval as one commit with few files, and compact at night.
6. **07:00 report.** Loads are idempotent: they replace or merge by receipt ID, so a late store is simply loaded again. A small table records which stores have delivered. The report shows "770 of 800 stores, 97 % of the usual sales", and a corrected version appears later. Never publish a wrong number silently.
7. **Stock in 15 minutes.** An aggregate per store and product, updated from the same deliveries, in a key-value or relational store. The dashboard reads one key. The nightly batch corrects drift against the counted stock.
8. **Personal data.** Receipts contain a random card number. Names and addresses live in one protected table. When a customer leaves, delete that row and the link: the receipts become anonymous (check with the data protection officer whether the pattern of purchases still identifies somebody). Old snapshots of that table must expire within the 30 days, and backups need a rule too.
9. **Retention.** Ten years of receipts with a write-once lock. Photos: 90 days, then deleted. That alone limits them to 11 TB.
10. **Access.** Store managers see their own store (row filter), analysts see no personal data (column mask), and every access to the customer table is logged.
11. **Cost.** At an assumed $0.02 per GB and month, 2.9 TB of receipts cost about $60 per month. The drivers are compute (queries that scan everything, clusters that run at night for nothing), photos without a deletion date, and people. Measures: partitions and sorting, automatic shutdown, lifecycle rules, a budget alarm per team.

Trade-offs to mention:
- warehouse (little work, one provider) against lakehouse (open files, more to operate);
- files every 15 minutes (simple, good enough) against a stream (fresher, harder);
- one shared definition of "net sales" (slower to agree) against freedom for each department (contradicting reports, as today).
</details>

**More practice:**

- [Lakehouse: A New Generation of Open Platforms that Unify Data Warehousing and Advanced Analytics (CIDR 2021)](https://www.cidrdb.org/cidr2021/papers/cidr2021_paper17.pdf) — the paper that explains the architecture and its reasons.
- [Apache Iceberg — Partitioning](https://iceberg.apache.org/docs/latest/partitioning/) — why partitions can be hidden from the people who write queries.
- [dbt — How we structure our dbt projects](https://docs.getdbt.com/best-practices/how-we-structure/1-guide-overview) — one widely used way to organise the layers from raw to business tables.
