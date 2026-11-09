<!-- kb_id: cs-db-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Databases
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**
Cover answers, then use Self-check. Add new Qs at the bottom (append-only preferred).

### Q1. Types of JOINs?
**Level:** Basic  
**Tags:** SQL  
**Answer:** INNER, LEFT/RIGHT/FULL OUTER, CROSS. Interviewers love NULL behavior of LEFT JOIN.

**Self-check:** Write a LEFT JOIN that finds users with no orders.

### Q2. What is 3NF?
**Level:** Basic  
**Tags:** normalization  
**Answer:** 2NF + no transitive dependency of non-key attrs on other non-keys. Reduces redundancy/anomalies.

**Self-check:** Normalize an example invoice table aloud.

### Q3. What are window functions?
**Level:** Intermediate  
**Tags:** SQL  
**Answer:** Computations across related rows without collapsing groups: RANK, SUM() OVER (PARTITION BY...).

**Self-check:** Running total per user.

### Q4. How do indexes help? Downsides?
**Level:** Intermediate  
**Tags:** indexes  
**Answer:** Speed equality/range lookups (B-tree). Cost: write overhead, space, wrong indexes hurt.

**Self-check:** Why `LIKE '%abc'` may not use B-tree?

### Q5. Explain ACID.
**Level:** Intermediate  
**Tags:** transactions  
**Answer:** Atomicity, Consistency, Isolation, Durability. Isolation levels trade anomaly protection vs throughput.

**Self-check:** Dirty read vs phantom read.

### Q6. Sharding vs replication?
**Level:** Advanced  
**Tags:** scale  
**Answer:** Replication copies data (HA/reads). Sharding splits data by key across nodes (write/storage scale). Hot keys & cross-shard joins are hard.

**Self-check:** Design shard key for multi-tenant SaaS.

### Q7. Explain CAP theorem practically.
**Level:** Advanced  
**Tags:** CAP  
**Answer:** Under network partition, system leans toward Consistency or Availability. Modern DBs offer tunable consistency.

**Self-check:** Where does your favorite DB sit?

### Q8. When choose document vs wide-column vs graph vs KV?
**Level:** Stretch  
**Tags:** NoSQL  
**Answer:** Doc: flexible JSON docs. Wide-column: huge sparse tables. Graph: relationships first. KV: simple ultra-fast lookups.

**Self-check:** Pick one for a social feed + why.


<!-- Superseded by interview/questions.md in v0.2.0 -->
