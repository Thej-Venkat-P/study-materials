# SD-20 · Online exams that survive the loss of a region

**Lesson:** [20 — Systems in several regions](../01-fundamentals/20_multi_region_systems.md) · **Lab:** [multi-region lab](../01-fundamentals/20_multi_region_systems_lab.ipynb) · ~60 min · Level: Core · updated: 2027-01-01 · [how to use the assignments](assignments.md)

**Prompt.** A company runs written exams for universities in the EU and in India. On a big day, **300,000 students** write at the same time: 200,000 in the EU and 100,000 in India. Last year the company's only region failed for two hours in the middle of an exam day, and 40,000 exams had to be repeated. Design a system that survives the loss of a whole region.

| Fact | Detail |
|---|---|
| Writing | the browser saves the answers every 20 seconds, about 1 KB each time. An exam takes 3 hours, and all answers of one student are about 10 KB |
| Submitting | at the end, the student presses "Submit" and closes the laptop |
| May be lost | a **submitted** exam: never. Unsubmitted answers: at most the last 20 seconds |
| May stand still | 5 minutes during an exam. Outside exam hours, half a day is acceptable |
| Exam hours | known months ahead: 8 weeks a year, 5 days a week, 10 hours a day |
| Contracts | answers from the EU must be stored and processed in the EU, answers from India in India |
| Regions | Frankfurt and Dublin, Mumbai and Hyderabad. Assume a round trip of 25 ms inside each pair and 150 ms between the pairs |
| Sign-in | through each university's own sign-in service |
| Team | 12 engineers, two of them on call |

**Deliver:**
- the numbers: writes per second in each area, app servers, and the share of the year with full load;
- a table with RPO and RTO for submitted exams, unsubmitted answers, the question papers and the teachers' statistics;
- your strategy for each area (from backup and restore up to active–active), with the reason;
- the path of one autosave and of one submission: who confirms what, and when;
- a failover in the middle of an exam, minute by minute, including who decides;
- what happens when Frankfurt is alive but can't reach Dublin;
- the list of things that both regions still share;
- one option that you rejected, with the reason.

**Rubric — a strong answer:**

- [ ] Treats the EU and India as two separate systems, and looks for the second region *inside* each area.
- [ ] Gives different promises to submitted exams, autosaves and statistics, instead of one RPO for everything.
- [ ] Copies submissions synchronously, and shows with numbers that 25 ms don't hurt here.
- [ ] Says what happens to a submission when the other region can't be reached.
- [ ] Uses the browser as another copy of the unsubmitted answers, with version numbers so that an old save can't replace a newer one.
- [ ] Has the full capacity of the second region running **before** the exam starts, and uses the calendar to pay for it only a few per cent of the year.
- [ ] Adds up detection, decision, promotion and routing, and stays below 5 minutes.
- [ ] Prevents two primaries, also when the old region comes back.
- [ ] Finds shared dependencies such as sign-in, DNS and deployment.
- [ ] Plans a drill on a real but harmless day.

**Hints**

<details><summary>Hint 1</summary>

Calculate first: 300,000 students, one save every 20 seconds. Then calculate how many hours of the year the full load exists. What does this say about the price of a complete second region?
</details>

<details><summary>Hint 2</summary>

Who still has the answers when Frankfurt disappears? Frankfurt and perhaps Dublin. Is there a third place? And when does this third place disappear as well?
</details>

<details><summary>Hint 3</summary>

Write a time line: the region fails at 10:00:00. When does somebody notice? Who decides, with which information? How does a browser that has talked to Frankfurt for an hour find out that Dublin is now responsible?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

**1. Numbers**

| | EU | India |
|---|---|---|
| Students at the same time | 200,000 | 100,000 |
| Autosaves, one every 20 s | 10,000/s | 5,000/s |
| Incoming data at 1 KB | 10 MB/s | 5 MB/s |
| App servers at 600 requests/s, plus a third as reserve | 17 + 6 = **23** | 9 + 3 = **12** |
| Database partitions at about 3,000 writes/s | 4 | 2 |

Full load exists for 8 × 5 × 10 = **400 hours, 4.6 % of the year**. A complete second region is expensive only if it runs all the time.

**2. Two systems, not one.** The EU and India share the code, but no database, no queue and no failover. Each area has a pair: Frankfurt with Dublin, Mumbai with Hyderabad. If Frankfurt fails, India doesn't notice. A company-wide report receives only counts without names, if the lawyers agree.

**3. Promises**

| Data | RPO | RTO in exam hours | How |
|---|---|---|---|
| Submitted exam | 0 | 5 min | stored in both regions before the student sees "received" |
| Unsubmitted answers | 20 s | 5 min | asynchronous copy, and the browser keeps everything |
| Question papers | 0, they don't change any more | 5 min | copied to both regions days before, encrypted; the key is released at the start |
| Teachers' statistics | 1 day | 1 day | calculated again from the answers |

**4. Strategy.** Active–passive in each area. In exam hours the second region runs with **full** capacity (hot standby), and a scheduled job checks two hours before each exam that it does. Outside exam hours it shrinks to a pilot light: a live copy of the data and two small servers. Every night, a backup goes to a separate account, against deletion by mistake or by an attacker.

*Rejected:* active–active with students spread over both regions. It saves no servers, because each region needs the capacity for everybody anyway. And one student with two open tabs could write in two places. *Also rejected:* one world-wide database. It breaks the contracts.

**5. An autosave**

1. The browser increases a version number for the answer, stores the answer locally and sends it.
2. Frankfurt stores it only if the version is higher than the stored one. So a late or repeated save does no harm.
3. Frankfurt confirms after its own commit. The copy reaches Dublin typically in less than a second.
4. The browser keeps all answers until the submission is confirmed.

After a failover, every browser sends its complete state once: 200,000 × 10 KB = 2 GB. Spread at random over 60 seconds, this is 33 MB/s and 3,300 requests per second, less than the normal load. So even the answers that Frankfurt had confirmed and not yet copied come back.

**6. A submission.** After "Submit", the browser may be gone in a second, so now the servers alone must be safe. Frankfurt commits and waits for Dublin: 25 ms more. Nobody notices this after three hours of writing. Even if 200,000 students submit within one minute, that is 3,300 per second, and only 3,300 × 0.025 ≈ 83 of them wait at any moment. Then the student sees a receipt with a code and the time.

**7. Frankfurt can't reach Dublin.** Three choices for submissions: refuse them, accept them in one region and say nothing, or accept them and say it honestly. Decision: after 2 seconds the page says "Received. Please keep this page open until the second confirmation". The browser keeps its copy, and a job delivers the second confirmation later, or by e-mail. An alarm goes to the team. During this time the RPO of zero is suspended, and everybody knows it.

**8. Failover, minute by minute**

| Time | Event |
|---|---|
| 0:00 | Frankfurt stops answering |
| 0:45 | checks from three places outside Frankfurt have failed three times; both people on call are paged |
| 2:00 | one of them looks at one page: outside checks, Dublin's health, age of Dublin's copy. They press **one button** |
| 2:15 | the script takes the right to write away from Frankfurt: it raises the **epoch** in Dublin, a number that increases with every change of the primary and that Dublin compares with each arriving write. Then it promotes Dublin |
| 3:00 | Dublin accepts writes |
| 3:00–3:45 | the browsers, which knew both addresses from the start, try the second one after two failures. They don't wait for DNS |
| afterwards | all exams in progress get 10 extra minutes with one command |

A person decides, because a wrong failover disturbs 200,000 students. But the person only says yes or no, and the script does the rest.

**9. No two primaries.** Each copy and each submission from Frankfurt carries the epoch. When Frankfurt comes back, its epoch is too low. Dublin refuses, and Frankfurt makes itself read-only. Even before that, Frankfurt couldn't give a final confirmation, because this needs Dublin's answer. Frankfurt is then compared with Dublin, differences go to a list, and it is filled again as the new standby. The way back happens on a day without exams.

**10. What both regions still share.** The university's sign-in: students sign in before the exam, and the session lasts for the whole exam plus one hour. DNS: both addresses are known to the browser. Deployment: never both regions on the same day, and no release in exam weeks. Certificates, the exam calendar, feature flags: a copy in each region.

**11. Drill.** Four weeks before each exam period, a mock exam with volunteers and simulated students runs, and Frankfurt is switched off in the middle. Measured: seconds to each step of the table, and the number of answers that are missing (target: 0).

**12. Trade-offs.** We pay for double capacity in 5 % of the year and for a small standby in the rest. The browser has more logic. Submissions depend on two regions, which makes the "please wait" state necessary. In return, the loss of a region costs a few minutes and no exam.
</details>

**More practice:**

- [GitHub — October 21 post-incident analysis](https://github.blog/news-insights/company-news/oct21-post-incident-analysis/) — 43 seconds without a connection, and a day of repair. Read it with section 7 and 9 of the outline next to it.
- [AWS — Disaster recovery options in the cloud](https://docs.aws.amazon.com/whitepapers/latest/disaster-recovery-workloads-on-aws/disaster-recovery-options-in-the-cloud.html) — the four strategies with diagrams.
- [DP-04 — Collaborative editor](DP-04_collaborative_editor_google_docs.md) — what changes when several people write the same text, and the browser is a replica for everybody.
