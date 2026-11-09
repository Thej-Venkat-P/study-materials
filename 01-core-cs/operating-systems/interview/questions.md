<!-- kb_id: cs-os-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Operating Systems

**Style:** beginner-detailed · **Count:** 10

Processes, threads, memory, concurrency.

### Q1. Process vs thread?
**Level:** Basic  
**Tags:** process

**Terms to know:**
- **Process:** Running program with its own memory space.
- **Thread:** Execution path sharing a process's memory.

**Answer:**
Processes are isolated; threads share memory and need locks for shared data. Threads are lighter to create; processes are safer for isolation.

**Example:**
Browser tabs may use processes; a web server may use threads per request.

**Self-check:** When prefer processes?

### Q2. What is a race condition?
**Level:** Intermediate  
**Tags:** race

**Terms to know:**
- **Race condition:** Result depends on timing of concurrent access to shared state.

**Answer:**
Two threads update the same variable without synchronization and lose updates.

**Example:**
counter += 1 in two threads

**Self-check:** How fix with a lock?

### Q3. Deadlock in plain English?
**Level:** Intermediate  
**Tags:** deadlock

**Terms to know:**
- **Deadlock:** Parties wait forever for each other's resources.
- **Mutex:** Mutual exclusion lock.

**Answer:**
A waits for B's lock while B waits for A's. Prevent with consistent lock ordering or timeouts.

**Example:**
two locks acquired in opposite order

**Self-check:** Four Coffman conditions name one.

### Q4. Virtual memory?
**Level:** Intermediate  
**Tags:** vm

**Terms to know:**
- **Virtual memory:** Per-process address space mapped to physical RAM/disk.
- **Page fault:** Needed page not in RAM.

**Answer:**
Gives isolation and the illusion of more memory via paging. Too little RAM → thrashing.

**Example:**
each process thinks it owns 0..N addresses

**Self-check:** What is thrashing?

### Q5. Context switch?
**Level:** Basic  
**Tags:** sched

**Terms to know:**
- **Context switch:** OS saves one task's CPU state and loads another's.

**Answer:**
Enables multitasking but costs time (cache coldness).

**Example:**
ready → running transition

**Self-check:** Why too many switches hurt?

### Q6. Mutex vs semaphore?
**Level:** Advanced  
**Tags:** sync

**Terms to know:**
- **Semaphore:** Counter for signaling/limiting concurrency.

**Answer:**
Mutex is ownership lock for exclusive sections; semaphore can allow N concurrent entries / signaling.

**Example:**
connection pool size semaphore

**Self-check:** Binary semaphore ≈ ?

### Q7. User vs kernel mode?
**Level:** Basic  
**Tags:** kernel

**Terms to know:**
- **Syscall:** Controlled request from user program to OS services.

**Answer:**
Kernel has privileged hardware access; apps ask via syscalls for safety.

**Example:**
read() syscall

**Self-check:** Why not let apps write any memory?

### Q8. Containers OS view?
**Level:** Advanced  
**Tags:** containers

**Terms to know:**
- **Namespace:** Isolates what a process sees.
- **cgroup:** Limits CPU/memory/IO.

**Answer:**
Docker uses namespaces+cgroups on the Linux kernel—not a separate OS.

**Example:**
pid/net namespaces

**Self-check:** VM vs container?

### Q9. IPC mechanisms?
**Level:** Intermediate  
**Tags:** ipc

**Terms to know:**
- **IPC:** Inter-Process Communication.

**Answer:**
Pipes, sockets, shared memory, queues, signals—trade speed vs convenience/safety.

**Example:**
localhost TCP between services

**Self-check:** Fastest typically?

### Q10. How OS knowledge helps DS/ML?
**Level:** Intermediate  
**Tags:** applied

**Terms to know:**
- **DataLoader workers:** Parallel processes loading training batches.

**Answer:**
Concurrency bugs, memory pressure, noisy neighbors on shared GPUs/CPUs, container limits—all show up in training/serving.

**Example:**
num_workers too high → thrash

**Self-check:** Symptom of RAM thrash while training?

