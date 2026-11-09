<!-- kb_id: cs-os-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Operating Systems

**Count:** 25

### Q1. Process vs thread?
**Level:** Basic  
**Tags:** process  
**Answer:** Process isolated memory; threads share address space & need sync.

**Self-check:** When prefer processes?

### Q2. What is a PCB?
**Level:** Basic  
**Tags:** pcb  
**Answer:** Process Control Block stores PID, state, registers, memory info for scheduling/context switch.

**Self-check:** What is context switch cost?

### Q3. Round robin vs priority scheduling?
**Level:** Intermediate  
**Tags:** sched  
**Answer:** RR fair time slices; priority may starve unless aging.

**Self-check:** Linux CFS idea?

### Q4. What is a race condition?
**Level:** Intermediate  
**Tags:** race  
**Answer:** Outcome depends on timing of concurrent access to shared state.

**Self-check:** Fix with mutex example.

### Q5. Mutex vs semaphore?
**Level:** Intermediate  
**Tags:** mutex  
**Answer:** Mutex ownership lock; semaphore signaling/counting can be >1.

**Self-check:** Binary semaphore ≈ mutex?

### Q6. Four deadlock conditions + prevention?
**Level:** Advanced  
**Tags:** deadlock  
**Answer:** ME, hold-wait, no-preempt, circular wait. Prevent via lock ordering / try-lock timeouts.

**Self-check:** Banker’s algorithm idea?

### Q7. Virtual memory benefits?
**Level:** Advanced  
**Tags:** vm  
**Answer:** Isolation, overcommit illusion, memory-mapped files, sharing pages (COW fork).

**Self-check:** Page fault path?

### Q8. Page replacement — LRU intuition?
**Level:** Advanced  
**Tags:** page  
**Answer:** Evict least recently used; true LRU expensive → approximations (clock).

**Self-check:** Thrashing?

### Q9. IPC mechanisms?
**Level:** Intermediate  
**Tags:** ipc  
**Answer:** Pipes, sockets, shared memory, message queues, signals, mmap.

**Self-check:** Fastest typically?

### Q10. fork/exec model?
**Level:** Intermediate  
**Tags:** fork  
**Answer:** fork copies process (COW); exec replaces image with new program.

**Self-check:** Why COW matters?

### Q11. Readers-writers problem?
**Level:** Advanced  
**Tags:** sync  
**Answer:** Allow concurrent readers XOR exclusive writer — fairness variants matter.

**Self-check:** Starvation case?

### Q12. Namespaces vs cgroups?
**Level:** Stretch  
**Tags:** container  
**Answer:** Namespaces isolate identity (pid/net/mnt); cgroups limit CPU/mem/IO.

**Self-check:** Relate to Docker.

### Q13. User mode vs kernel mode?
**Level:** Basic  
**Tags:** kernel  
**Answer:** Privileged kernel executes syscalls; user apps trap via syscall interface.

**Self-check:** Why separation?

### Q14. What is a system call?
**Level:** Intermediate  
**Tags:** syscall  
**Answer:** Controlled entry to kernel services (read, write, mmap, clone…).

**Self-check:** strace use?

### Q15. Blocking vs non-blocking I/O?
**Level:** Advanced  
**Tags:** io  
**Answer:** Blocking waits; non-blocking returns; async/evented scales connections.

**Self-check:** select/epoll idea?

### Q16. Hard vs soft realtime?
**Level:** Stretch  
**Tags:** rtos  
**Answer:** Hard: miss deadline = failure; soft: best effort latency.

**Self-check:** DS relevance?

### Q17. Stack vs heap?
**Level:** Intermediate  
**Tags:** mem  
**Answer:** Stack: frames/locals; heap: dynamic alloc. Overflows & fragmentation issues.

**Self-check:** Who frees heap?

### Q18. What is NUMA?
**Level:** Advanced  
**Tags:** numa  
**Answer:** Non-uniform memory access across CPU sockets — locality matters for performance.

**Self-check:** When care in training?

### Q19. File descriptor?
**Level:** Basic  
**Tags:** file  
**Answer:** Integer handle to kernel file/socket object in process table.

**Self-check:** stdin fd number?

### Q20. Lock-free programming idea?
**Level:** Advanced  
**Tags:** lock  
**Answer:** Use atomics/CAS to avoid mutex; harder correctness (ABA).

**Self-check:** When worth it?

### Q21. Zombie vs orphan process?
**Level:** Intermediate  
**Tags:** zombie  
**Answer:** Zombie: finished but not wait()ed; orphan: parent died, reparented.

**Self-check:** How prevent zombies?

### Q22. What is eBPF used for?
**Level:** Stretch  
**Tags:** ebpf  
**Answer:** Safe kernel programmability for observability/networking without modules.

**Self-check:** perf alternative?

### Q23. How OS scheduling affects ML training?
**Level:** Advanced  
**Tags:** sched-ml  
**Answer:** Noisy neighbors, CPU pinning, I/O wait on dataloaders — isolate resources.

**Self-check:** dataloader workers tip?

### Q24. Copy-on-write after fork?
**Level:** Intermediate  
**Tags:** cow  
**Answer:** Pages shared read-only until write → then copied. Speeds fork.

**Self-check:** Container start relevance?

### Q25. What is thrashing?
**Level:** Basic  
**Tags:** thrashing  
**Answer:** System spends time paging not working — too little RAM for working set.

**Self-check:** Symptom?

