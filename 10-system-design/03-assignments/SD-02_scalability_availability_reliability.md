# SD-02 · Keep an exam-results portal alive on results day

**Lesson:** [02 — Scalability, availability and reliability](../01-fundamentals/02_scalability_availability_reliability.md) · ~45 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A university publishes exam results twice a year, at **9:00 sharp**. The portal has **200,000 students**. On a normal day it receives 5 requests per second. On results day nearly everybody logs in within 10 minutes and makes about 5 requests. Last time the portal was down for two hours.

Today everything runs on **one virtual machine**:
- the web application, with login sessions in its memory;
- the database;
- the result sheets as PDF files on the local disk;
- a backup every night at 02:00, stored on the same machine.

Targets:
- **Availability:** 99.95 % in the month of the results.
- **Data:** at most **5 minutes** of entered grades may be lost (RPO), even if the building burns down.
- **Recovery:** if one data centre is lost, the portal is back within **30 minutes** (RTO).
- Three people run it, and money is short: no large installation that idles all year.

**Deliver:**
- the minutes of downtime that 99.95 % allows in 30 days;
- a list of all single points of failure and all hidden state in the current setup;
- the load on results day, and the number of servers;
- the new design (one diagram) and its availability, calculated;
- how you meet RPO and RTO, and how you test that;
- what happens at 8:59, and what students see if something breaks anyway.

**Rubric — a strong answer:**

- [ ] Converts 99.95 % into about 22 minutes per 30 days, and notes that one slow manual repair uses it up.
- [ ] Finds the hidden state: sessions in memory, files on the disk, the backup on the same machine.
- [ ] Estimates the burst from students and seconds, not from "3 × the daily average".
- [ ] Uses the fact that published results **do not change** and that each student reads only one record.
- [ ] Prepares the capacity **before** 9:00 instead of trusting automatic scaling.
- [ ] Runs in two zones and checks that the surviving zone can carry the load alone.
- [ ] Calculates the availability of the chain, and says why the real value will be lower.
- [ ] Meets the RPO with continuous replication or log shipping **plus** backups in another place, and rehearses the restore.
- [ ] Describes a degraded mode: results stay readable although the database is down.

**Hints**

<details><summary>Hint 1</summary>

200,000 students × 5 requests in 600 seconds is only the average of the ten minutes. The first minute will be worse. And one of the five requests is much more expensive than the others. Which one?
</details>

<details><summary>Hint 2</summary>

How large are all results together, if one student has 2 KB? Would that fit into the memory of every single app server? What would that mean for the database at 9:00?
</details>

<details><summary>Hint 3</summary>

"A backup" and "a second copy that is always up to date" protect against different accidents. What happens to each of them if somebody deletes the wrong table?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Budget.** 0.05 % of 30 days = **21.6 minutes**. Failures must be handled automatically; nobody can be woken, drive to the office and restore a server in that time.
2. **Single points of failure:** the machine, its disk, the building, the network connection, the backup. **State:** sessions, PDF files.
3. **Load.** 200,000 × 5 ÷ 600 s = 1,667 requests/s on average, so assume 3 × that in the first minute: **5,000 per second**. That is 1,000 times a normal day. At 600 requests/s per server (60 % of 1,000): **9 servers**.
4. **The hidden bottleneck is the login.** Up to 1,000 logins per second at peak. Checking a password is deliberately slow, say 100 ms of CPU time, so the logins alone keep **100 CPU cores** busy. Remedies: let students log in from the evening before (sessions stay valid until noon), use the university's central login, and limit how many logins are processed per second, with a friendly waiting page.
5. **Results are read-only.** 200,000 × 2 KB = **400 MB**. Write them to files the evening before, and let each app server load them into memory. At 9:00 a switch makes them visible. Now neither the database nor the file system is on the path of a student.
6. **Design.** Managed load balancer → app servers in two zones, stateless → results in memory, sessions as signed tokens or in a small shared store → PDFs in object storage behind a CDN with personal, time-limited links → database with a synchronous standby in the second zone, used only for entering grades.
7. **Capacity.** One zone may fail, so each zone must carry the full load: 2 × 9 = **18 small servers for one day**, started at 7:00 and tested. On normal days two servers are enough. Renting 16 extra servers for a few hours is cheap.
8. **Availability.** Each zone with 99 %: 1 − 0.01² = 99.99 %. With a load balancer of 99.99 % the chain reaches **99.98 %**, about 9 minutes per month. In reality less: a bad release or a wrong configuration hits both zones. So: no changes in the 24 hours before.
9. **RPO and RTO.** The synchronous standby covers the loss of one zone without losing data and takes over in one or two minutes. It does **not** help against a deleted table, because the deletion is copied as well. So also ship the database log every few minutes to object storage in another region (point-in-time recovery). Measure the restore twice a year: it must take less than 30 minutes.
10. **If it breaks anyway.** Database down: results still work, only the entry of grades stops. Everything overloaded: a static page says when to come back, and spreads the return over some minutes.
11. **Trade-offs.** Results in memory are fast and robust, but a correction needs a new file and a reload. Renting servers for a day needs a rehearsal, but costs far less than owning them.
</details>

**More practice:**

- [Google SRE book — addressing cascading failures](https://sre.google/sre-book/addressing-cascading-failures/) — what overload does to a group of servers, and how to test for it.
- [AWS whitepaper — disaster recovery options in the cloud](https://docs.aws.amazon.com/whitepapers/latest/disaster-recovery-workloads-on-aws/disaster-recovery-options-in-the-cloud.html) — four strategies from cheap backups to several active regions.
- [Static stability using Availability Zones (Amazon Builders' Library)](https://aws.amazon.com/builders-library/static-stability-using-availability-zones/) — why capacity must be there before a zone fails.
