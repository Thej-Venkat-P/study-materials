<!-- kb_id: cs-os-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Operating Systems
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**
Cover answers, then use Self-check. Add new Qs at the bottom (append-only preferred).

### Q1. Process vs thread?
**Level:** Basic  
**Tags:** process  
**Answer:** Process: isolated memory. Threads: shared address space, lighter context, need sync.

**Self-check:** How do race conditions arise?

### Q2. What is virtual memory?
**Level:** Intermediate  
**Tags:** memory  
**Answer:** Abstraction mapping virtual addresses to physical pages; isolation, overcommit/swap.

**Self-check:** What is a page fault?

### Q3. Deadlock conditions?
**Level:** Advanced  
**Tags:** concurrency  
**Answer:** Mutual exclusion, hold-and-wait, no preemption, circular wait. Prevent by lock ordering / timeouts.

**Self-check:** Give a real deadlock story.

<!-- superseded 2026-07-19 -->
