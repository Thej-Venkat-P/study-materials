# Memory management — addresses, paging and the page table

**02 · Core CS › Operating systems · Lesson 07** · ~110 min · Level: Core · Prerequisites: [lesson 02 — Processes](02_processes.md), [lesson 06 — Deadlocks](06_deadlocks.md) · updated: 2026-11-20

## What you'll learn

- Explain the difference between **logical (virtual)** and **physical** addresses, and what the **MMU** does.
- Compare **contiguous allocation** policies (first, best, worst fit) and tell **internal** from **external fragmentation**.
- Translate a logical address by hand with a **page table**: page number, offset, frame number.
- Explain why a flat page table is too big and how **multi-level page tables** fix it.
- Describe the **TLB**, and compute an **effective access time** from a hit ratio.
- Explain **segmentation**, **page protection bits**, **shared pages** and **huge pages**, and read a real `/proc/<pid>/maps`.

## Big picture

A hotel has numbered rooms on a real floor plan, but each guest is handed a key card that says "your room 1". The front desk (the **MMU**, memory management unit) quietly translates "room 1" into the real room, and a guest cannot even name a room that belongs to someone else. The guests can be moved around between real rooms and never notice.

That is memory management. Each process gets its own private **address space**, a clean range of addresses starting from 0, while the OS and a piece of hardware map those addresses onto the shared physical RAM. This gives three things at once:

| Goal | How the mapping delivers it |
|---|---|
| **Isolation** | a process can only name addresses in its own map; another process's memory is simply not there |
| **Flexibility** | the OS can put a process's pieces anywhere in RAM, move them, or leave some out ([lesson 08](08_virtual_memory.md)) |
| **Convenience** | every program is compiled as if it owns the memory, and the same program runs many times |

Where it shows up later: **virtual memory** (lesson 08) is this machinery plus "pages may live on disk"; **containers** limit memory with the same accounting ([lesson 10](10_os_for_data_and_ml_engineers.md)); in ML, **out-of-memory kills** and `mmap`-ed datasets ([lesson 09](09_storage_file_systems_and_io.md)) are page-table behaviour in disguise.

## 1. Logical and physical addresses

- A **logical address** (or **virtual address**) is what a program uses: the number in a pointer.
- A **physical address** is a real position in the RAM chips.
- The **MMU** is hardware inside the CPU that converts every logical address to a physical one on each memory access. The OS sets up the translation tables; the hardware uses them at full speed, with no system call.

```mermaid
flowchart LR
    CPU["CPU: program uses logical address"] --> MMU["MMU: translates using the process's tables"]
    MMU -->|"valid"| RAM["Physical address on the memory bus"]
    MMU -->|"invalid or not allowed"| TRAP["Trap to the OS: page fault or protection fault"]
```

The earliest scheme, still the clearest, is the **base and limit register pair**. The process has a *base* (where its memory starts in RAM) and a *limit* (its size). Every address is checked against the limit, then added to the base:

```text
logical address 300, base 14000, limit 4000
check:  300 < 4000  ok       physical = 14000 + 300 = 14300
logical address 5000: 5000 >= 4000 -> trap (the program is killed with a segmentation fault)
```

This gives isolation and lets the OS **relocate** a process by copying it and changing the base. The cost is that each process needs one **contiguous** block of physical memory, and that causes the problems of the next section.

## 2. Contiguous allocation and fragmentation

If every process needs a single block of RAM, the free memory turns into a set of **holes** of different sizes. When a new process arrives, the OS has to choose a hole:

| Policy | Rule | Behaviour |
|---|---|---|
| **First fit** | the first hole big enough | fast; tends to chop up the start of memory |
| **Best fit** | the smallest hole big enough | leaves tiny useless slivers; slow if the list is not sorted |
| **Worst fit** | the largest hole | leaves big remainders; in practice does worst |

A classic exercise: holes of **100, 500, 200, 300, 600 KB** (in that order), and processes arriving of **212, 417, 112, 426 KB**.

| Policy | 212 | 417 | 112 | 426 |
|---|---|---|---|---|
| **First fit** | 500 (leaves 288) | 600 (leaves 183) | 288 (leaves 176) | **no hole big enough** |
| **Best fit** | 300 (leaves 88) | 500 (leaves 83) | 200 (leaves 88) | 600 (leaves 174) |
| **Worst fit** | 600 (leaves 388) | 500 (leaves 83) | 388 (leaves 276) | **no hole big enough** |

**What just happened:** best fit placed all four processes; first and worst fit could not place the last one although the *total* free memory is plenty (e.g. after first fit: 100 + 176 + 200 + 300 + 183 = 959 KB, but no piece is 426 KB). That is **external fragmentation**: enough free memory in total, but split into holes that are individually too small. (No policy always wins; a different order of arrivals can reverse the ranking.)

Two kinds of fragmentation, which are often confused:

| | **External** | **Internal** |
|---|---|---|
| Where is the waste | *between* allocations (the holes) | *inside* an allocation (given more than asked for) |
| Cause | variable-size contiguous blocks | fixed-size blocks, e.g. a 4 KiB page for a 1 byte request |
| Fix | compaction (slide everything together, costly), or paging | smaller blocks, a better size match |

**Compaction** (moving processes to merge the holes) needs relocation and a lot of copying, which is why real systems chose a different solution: let a process's memory be **non-contiguous**.

## 3. Paging

Cut **logical memory** into fixed-size blocks called **pages** and **physical memory** into blocks of the same size called **frames**. Any page can go into any free frame, so external fragmentation disappears: every free frame is usable. A **page table** per process records which frame holds each page.

A logical address is split in two:

```text
logical address  =  | page number p | offset d |
```

The **offset** is the position inside the page; the number of offset bits is log2(page size). A 4 KiB page has 12 offset bits. The page number indexes the page table; the entry gives a **frame number f**; the physical address is `f × page size + d`.

```mermaid
flowchart LR
    LA["Logical address: page p, offset d"] --> PT["Page table: index p, read frame f"]
    PT --> PA["Physical address: frame f, offset d"]
    PA --> RAM["Physical memory"]
    LA -.->|"offset d is copied unchanged"| PA
```

### A translation by hand

Page size 1 KiB (1024 bytes, so 10 offset bits). A process has this page table:

| Page | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| **Frame** | 5 | 2 | 7 | 1 |

Translate logical address **3,000**:

1. page = 3000 // 1024 = **2**, offset = 3000 mod 1024 = **952**.
2. page table[2] = frame **7**.
3. physical = 7 × 1024 + 952 = 7168 + 952 = **8,120**.

And logical address 100: page 0, offset 100, frame 5, physical 5 × 1024 + 100 = **5,220**. Two *adjacent-looking* logical pages live in unrelated frames; the program never sees that.

**What just happened:** division by a power of two is just splitting the bits, so the hardware does it for free: the high bits are the page number, the low bits the offset. Only the page number is looked up; the offset passes through unchanged.

### What a page table entry holds

A **page-table entry (PTE)** is more than a frame number. It also carries **control bits**:

| Bit | Meaning |
|---|---|
| **Present / valid** | is the page in RAM? If 0, any access traps ([lesson 08](08_virtual_memory.md) uses this for pages on disk) |
| **Read / write / execute** | what the process may do; a write to a read-only page traps (this is how code is protected and how copy-on-write works) |
| **User / supervisor** | may user mode touch it, or only the kernel |
| **Accessed (reference)** | the hardware sets it on any use: the input to replacement policies in lesson 08 |
| **Dirty** | the hardware sets it on a write: a dirty page must be saved before its frame is reused |

On Linux you can see these permissions per region in `/proc/<pid>/maps`, which lists the **virtual memory areas** of a process (the kernel's higher-level view that the page tables implement). Output of `python3` reading its own map, trimmed (Linux 7.0.0, x86-64, address columns kept as the kernel prints them; the heap and stack positions differ on every run because of address-space randomisation, `randomize_va_space = 2` on this machine):

```text
00400000-00422000 r--p 00000000 fc:01 <inode>   /usr/bin/python3.14
00422000-007a8000 r-xp 00022000 fc:01 <inode>   /usr/bin/python3.14
007a8000-00a86000 r--p 003a8000 fc:01 <inode>   /usr/bin/python3.14
00a87000-00b22000 rw-p 00686000 fc:01 <inode>   /usr/bin/python3.14
25d53000-25f17000 rw-p 00000000 00:00 0         [heap]
7fffdcaa0000-7fffdcac2000 rw-p 00000000 00:00 0 [stack]
```

**What just happened:** every line is a range of addresses (all multiples of 4096, the page size from `getconf PAGE_SIZE`) with permissions `r`/`w`/`x` and `p` (private, copy-on-write). The program's **code** is `r-xp` (readable and executable, not writable), its constants `r--p`, its writable data `rw-p`; the heap and stack are `rw-p` with no file behind them (`00:00 0`). A write to the `r-xp` range, or a jump into the stack, makes the MMU trap. In total this Python process had 47 such areas and about 11 MiB mapped from files and 5 MiB of anonymous memory.

### Shared pages and copy-on-write

Because the mapping is per process, two processes can point their page-table entries at the **same frame**. This is how the C library, loaded by every program, exists **once** in RAM and is shared (the `r-xp` lines for `libc.so.6` appear in every process's map). After `fork()` ([lesson 02](02_processes.md)) parent and child share all frames **read-only**; the first write by either triggers a fault, the kernel copies just that one page, and from then on the two have private copies: **copy-on-write**, the reason `fork` is cheap.

## 4. Page-table size and multi-level tables

How big is the page table? On a 32-bit machine with 4 KiB pages the address has 20 bits of page number, so 2^20 = 1,048,576 entries; at 4 bytes each, **4 MiB per process**. Painful but possible. On a 64-bit machine using 48 bits of address (what x86-64 hardware provides today; this machine reports "48 bits virtual, 39 bits physical") there are 2^36 pages; at 8 bytes per entry that is **512 GiB of page table per process**, absurd, since a typical process uses a few megabytes.

The insight: address spaces are **sparse**. Most of a process's 256 TiB of addresses are unused. **Multi-level (hierarchical) page tables** use a tree and create only the parts that are in use:

```mermaid
flowchart TD
    VA["48-bit virtual address: 9 bits, 9 bits, 9 bits, 9 bits, 12-bit offset"] --> L4["Level 4 table (512 entries), found via the CPU register CR3"]
    L4 -->|"index 1"| L3["Level 3 table"]
    L3 -->|"index 2"| L2["Level 2 table"]
    L2 -->|"index 3"| L1["Level 1 table: entries hold frame numbers"]
    L1 -->|"frame + offset"| PA["Physical address"]
```

Each table is exactly one page (512 entries × 8 bytes = 4096 bytes), so the tables themselves can be placed in any frame. If a whole region of the address space is unused, the top-level entry for it is marked invalid and **no lower tables exist** for it. Splitting a real address (a sample address, split by the same arithmetic the hardware uses):

```text
virtual address 0x7ffd12345678 -> level indices [255, 500, 145, 325], offset 1656
```

**What just happened:** the 48-bit address was cut into four 9-bit indices (255, 500, 145, 325, each from 0 to 511) and a 12-bit offset (0x678 = 1656). To translate, the hardware reads the table entry at index 255 of level 4, which points to a level-3 table, reads entry 500 there, and so on: **four memory reads** to reach the frame, then one more to read the actual data. A small price in space, a large one in time, which the next section repairs.

The kernel keeps count of this overhead: `VmPTE` in `/proc/<pid>/status` showed **72 kB** of page tables for the small Python process (VmRSS 12 MB), and `/proc/meminfo` showed `PageTables: 136204 kB` for the whole machine, about 0.4% of its 30 GiB of RAM (same machine, Linux 7.0.0).

Facts that depend on the platform, as of November 2026: x86-64 and ARM64 use 4 levels for 48-bit addresses, and both can optionally use **5 levels** (57-bit, 128 PiB) for very large machines (Linux supports this on x86-64 since 4.14); RISC-V "Sv39" uses 3 levels with 39-bit addresses (the xv6 teaching OS does too); 32-bit x86 used 2 levels (10 + 10 + 12 bits).

## 5. The TLB: making translation fast

Four memory reads to translate each address would make the computer four to five times slower. The fix is a small, very fast cache inside the CPU: the **TLB** (translation lookaside buffer). It remembers recent *page → frame* translations. On each access:

1. look the page number up in the TLB (about 1 clock cycle);
2. **TLB hit:** the frame is known at once; access memory;
3. **TLB miss:** walk the page table (hardware on x86 and ARM, software-managed on some other CPUs), then store the translation in the TLB.

TLBs are small (tens to a few thousand entries per level) and work because of **locality**: programs reuse the same few pages again and again, so hit rates of **98–99%** are normal.

### Effective access time

Assume the TLB lookup costs 1 ns, one memory access 100 ns, a hit ratio of **98%** and a single-level page table (one extra memory read on a miss):

- hit: 1 + 100 = **101 ns**;
- miss: 1 + 100 (page table) + 100 (data) = **201 ns**;
- **EAT = 0.98 × 101 + 0.02 × 201 = 98.98 + 4.02 = 103.0 ns**, only 3% slower than raw memory.

With a hit ratio of 80%: 0.8 × 101 + 0.2 × 201 = 121 ns: 21% slower. With a 4-level table a miss costs 1 + 4 × 100 + 100 = 501 ns, so the hit ratio matters even more. (Real CPUs also cache the upper-level entries themselves and overlap work; the formula is the textbook model.)

Because the TLB belongs to one address space, a **context switch** ([lesson 02](02_processes.md)) must flush it or tag its entries with a process identifier (**ASID** on ARM and RISC-V, **PCID** on x86), otherwise the next process would use the previous one's translations. This is part of the hidden cost of context switches: the new process starts with a cold TLB.

## 6. Segmentation

Paging splits memory into equal, meaningless blocks. **Segmentation** splits it into **logical units that the programmer would recognise**: code, heap, stack, one for each library. A logical address is a pair `(segment, offset)`. A **segment table** holds a *base* and a *limit* for each segment; the hardware checks `offset < limit` and adds the base, exactly like the base-and-limit pair, but once per segment.

| | **Paging** | **Segmentation** |
|---|---|---|
| Unit | fixed-size page | variable-size segment, with a meaning |
| Visible to the programmer | no | yes (in the address) |
| External fragmentation | none | yes (segments of different sizes) |
| Internal fragmentation | yes, up to one page per region | none |
| Protection and sharing | per page: possible but fiddly to line up with program structure | natural: "code segment, read-only, shared" |

Pure segmentation fell out of favour because of external fragmentation. **x86-64 still has segment registers** but in 64-bit mode their bases are treated as 0 (except `FS` and `GS`, used for thread-local storage); modern systems use **paging for everything** and the "segments" you see in a process map (text, data, heap, stack) are a software notion made of page ranges, as in the `/proc/<pid>/maps` above. A few systems combine the two (segments that are paged).

## 7. Page sizes and huge pages

The page size is a trade-off:

| Smaller pages (4 KiB) | Larger pages (2 MiB, 1 GiB) |
|---|---|
| less internal fragmentation | more waste per allocation |
| bigger page tables | smaller tables, shorter walks |
| each TLB entry covers little memory | each TLB entry covers 512 times more |
| fine-grained sharing and protection | coarse |

Databases and ML workloads that touch many gigabytes suffer TLB misses with 4 KiB pages, so Linux offers **huge pages** of 2 MiB (and 1 GiB): explicitly reserved ones (`hugetlbfs`) and **transparent huge pages** (THP), where the kernel merges ranges automatically. On this machine (Linux 7.0.0):

```text
$ cat /sys/kernel/mm/transparent_hugepage/enabled
always [madvise] never
$ grep -E "Hugepagesize|HugePages_Total" /proc/meminfo
HugePages_Total:       0
Hugepagesize:       2048 kB
```

**What just happened:** the brackets mark the active setting, `madvise`: THP is used only for memory regions that a program asks for with `madvise(MADV_HUGEPAGE)`. No explicit huge pages are reserved (`HugePages_Total: 0`), and the huge page size is 2048 kB. Distributions differ (some default to `always`; database vendors often advise `madvise` or `never` because background merging can cause latency spikes), so check the setting before tuning.

## Visualize it

The whole path of one memory access in a modern CPU, with the costs, as a flow:

```mermaid
flowchart TD
    A["Program loads from a virtual address"] --> B{"Translation in the TLB?"}
    B -->|"hit, about 1 ns"| E["Physical address known"]
    B -->|"miss"| C["Hardware walks the page table: up to 4 memory reads"]
    C --> D{"Page present, permissions ok?"}
    D -->|"no"| F["Trap to the OS: page fault or segmentation fault"]
    D -->|"yes"| G["Fill the TLB"]
    G --> E
    E --> H["Access the cache, then RAM"]
```

**Reading the diagram:** the common case is the top path, a TLB hit; the page-table walk is the slow path; and the red-flag outcome is the trap: **a trap is not always an error**. In [lesson 08](08_virtual_memory.md), a "not present" trap is how a page is brought in from disk on demand; in this lesson, a write to a copy-on-write page traps and the kernel makes the private copy. Only an access to an address with no mapping at all, or a forbidden kind of access, ends in a segmentation fault.

## Common mistakes

- **Mixing up pages and frames.** A page is a block of *logical* memory; a frame is a block of *physical* memory. The page table maps pages to frames, never the other way round.
- **Mixing up internal and external fragmentation.** Paging eliminates external fragmentation but causes internal fragmentation (the last page of each region is partly empty). Variable-size contiguous allocation has the opposite problem.
- **Forgetting that the offset is not translated.** Only the page number is looked up; the offset is copied. A common calculation error is to multiply the whole address by something.
- **Saying "the OS translates every address".** The hardware (MMU and TLB) does it on every access; the OS only builds the tables and handles the traps.
- **Computing a flat page table for a 64-bit machine and concluding paging cannot work.** Real systems use multi-level tables that exist only for regions in use.
- **Treating the TLB as an ordinary data cache.** It caches *translations*, not data; it has its own miss cost and must be flushed or tagged at context switches.
- **Reading `VSZ` (virtual size) as memory use.** A process can map far more than it uses; look at resident size (`RSS`) and, when sharing matters, the proportional set size ([lesson 10](10_os_for_data_and_ml_engineers.md)).
- **Believing a segmentation fault always means "bad pointer arithmetic".** It means the MMU refused an access: unmapped address, or a forbidden kind (writing to read-only memory, executing data).
- **Assuming the same virtual address means the same memory in two processes.** Address 0x400000 in process A and in process B map to different frames, unless deliberately shared.
- **Assuming addresses are stable across runs.** Address-space layout randomisation (ASLR) moves the stack, heap and libraries every run, so never hard-code them.

## Interview corner

**Q1. What is the difference between a logical and a physical address, and who does the translation?**

<details><summary>Answer</summary>

A logical (virtual) address is generated by the program and is only meaningful within its own address space; a physical address is a location in RAM. The MMU, a piece of hardware in the CPU, translates on every memory access using tables built by the OS, so no system call is involved. The OS handles setup (page tables, base/limit registers) and the traps the MMU raises.
</details>

**Q2. What is fragmentation? Explain internal and external, and which one paging suffers from.**

<details><summary>Answer</summary>

Fragmentation is memory that is free or allocated but unusable. **External** fragmentation: enough free memory in total but in holes that are each too small for a request (contiguous variable-size allocation). **Internal**: waste inside an allocated block, such as the unused tail of a fixed-size block. Paging has no external fragmentation, since any frame fits any page, but it has internal fragmentation: on average about half a page per region.
</details>

**Q3. Translate a logical address with a page table. Give an example.**

<details><summary>Answer</summary>

Split the address into page number and offset (page number = address // page size; offset = address mod page size), look up the frame in the page table, and compute frame × page size + offset. With 1 KiB pages and page 2 mapped to frame 7, address 3000 is page 2, offset 952, physical address 7 × 1024 + 952 = 8120.
</details>

**Q4. Why do we use multi-level page tables?**

<details><summary>Answer</summary>

A flat table for a 48-bit address space with 4 KiB pages would need 2^36 entries, 512 GiB at 8 bytes each, per process, even though most of the address space is unused. A multi-level table is a tree of page-sized tables where whole unused regions are represented by a single invalid entry in an upper level, so memory is spent only on the parts of the address space actually in use. The cost is extra memory reads on a TLB miss (four on x86-64), which the TLB hides.
</details>

**Q5. What is a TLB, and how do you compute the effective access time?**

<details><summary>Answer</summary>

The TLB is a small, fast hardware cache of page-to-frame translations. EAT = hit ratio × (TLB time + memory time) + miss ratio × (TLB time + page-table reads × memory time + memory time). With 1 ns TLB, 100 ns memory and a 98% hit ratio on a single-level table: 0.98 × 101 + 0.02 × 201 = 103 ns. It works because of locality, and must be flushed or tagged with an address-space ID when the OS switches processes.
</details>

**Q6. What is copy-on-write and why is `fork()` fast?**

<details><summary>Answer</summary>

After `fork`, parent and child page tables point to the same frames, marked read-only. When either one writes, the MMU traps, the kernel copies only that page into a new frame, updates the writer's table to point to it with write permission, and resumes. Pages never written are never copied, so `fork` costs about as much as copying the page tables, and `fork` followed by `exec` copies almost nothing.
</details>

**Q7. Paging versus segmentation?**

<details><summary>Answer</summary>

Paging uses fixed-size, invisible blocks: no external fragmentation, easy allocation, but protection and sharing are by page. Segmentation uses variable-size units that match program structure (code, data, stack), which makes protection and sharing natural but brings external fragmentation. Modern OSes use paging; the x86-64 segment registers are mostly vestigial (bases are zero, apart from FS and GS for thread-local storage).
</details>

## Exercises

### Exercise 1 — translate (easy)

Page size 4 KiB (4096 bytes). The page table starts: page 0 → frame 9, page 1 → frame 3, page 2 → frame 6, page 3 → frame 0. Translate logical addresses **5,000** and **12,300**.

<details><summary>Solution</summary>

5000 = 1 × 4096 + 904 → page 1, offset 904, frame 3: 3 × 4096 + 904 = 12,288 + 904 = **13,192**.
12300 = 3 × 4096 + 12 → page 3, offset 12, frame 0: 0 × 4096 + 12 = **12**.
(Frame 0 is a valid frame; a frame number of 0 is not "no mapping": that is what the valid bit is for.)
</details>

### Exercise 2 — how many bits? (easy)

A system has 32-bit logical addresses and 4 KiB pages. How many bits are the page number and the offset, and how many entries does a flat page table have?

<details><summary>Solution</summary>

4 KiB = 2^12, so the offset is **12 bits** and the page number is 32 − 12 = **20 bits**. The flat page table has 2^20 = **1,048,576** entries (4 MiB at 4 bytes per entry).
</details>

### Exercise 3 — fit policies (medium)

Free holes in order: **150, 350, 100, 250 KB**. Place requests **120, 300, 200 KB** (in this order) with best fit and with first fit. Which policy places all of them?

<details><summary>Solution</summary>

**First fit:** 120 → hole 150 (leaves 30); 300 → 350 (leaves 50); 200 → first hole ≥ 200 is 250 (leaves 50). All placed.
**Best fit:** 120 → smallest hole ≥ 120 is 150 (leaves 30); 300 → 350 (leaves 50); 200 → 250 (leaves 50). All placed as well.
Both succeed here; the leftovers are the same. The lesson: the fit policies only differ on some workloads, and neither is always better (the example in section 2 separates them).
</details>

### Exercise 4 — effective access time (medium)

TLB lookup 2 ns, memory access 80 ns, hit ratio 95%, single-level page table. Compute the EAT, and the hit ratio needed to get the EAT under 85 ns.

<details><summary>Solution</summary>

Hit: 2 + 80 = 82. Miss: 2 + 80 + 80 = 162. EAT = 0.95 × 82 + 0.05 × 162 = 77.9 + 8.1 = **86.0 ns**.
For EAT < 85: 82h + 162(1 − h) < 85 → 162 − 80h < 85 → h > 77/80 = **96.25%**.
</details>

### Exercise 5 — two-level layout (hard)

A 32-bit address space with 4 KiB pages and 4-byte entries is translated by a two-level table whose second-level tables are one page each. How many bits index each level? How much memory do the page tables of a process use if it has just one contiguous 8 MiB region mapped at the bottom of the address space?

<details><summary>Solution</summary>

Offset 12 bits; the 20-bit page number is split so that each table fits one page: a page holds 4096 / 4 = 1024 entries = 2^10, so **10 bits for each level** (10 + 10 + 12 = 32). One top-level table (4 KiB). 8 MiB / 4 KiB = 2048 pages, which need 2048 / 1024 = 2 second-level tables (each covers 4 MiB). Total = 1 + 2 = 3 tables × 4 KiB = **12 KiB**, instead of 4 MiB for a flat table.
</details>

### Exercise 6 — design: why does a stack overflow fault but a big array does not? (hard)

A process reads `a[i]` with `i` far past the end of a 4 KiB array in the heap and gets garbage with no crash; a different bug writes 10 MiB past the end of a different array and crashes with a segmentation fault. Explain both outcomes in terms of pages.

<details><summary>Solution</summary>

Protection is by page, not by byte. Reading just past the array's end usually stays within the same page or the next page of the heap, which is mapped, readable and holds other data: no fault, only garbage (or silently corrupted data on a write). Going 10 MiB past, the address eventually lands on a page with no mapping or with the wrong permission (a gap between the heap and the next region, a read-only page), and the MMU traps: segmentation fault. The hardware can only catch violations that cross a page boundary into an invalid or forbidden page, which is why tools such as AddressSanitizer and guard pages exist.
</details>

## Recap

- A **logical address** is translated by the **MMU** into a **physical address** with tables set up by the OS; this gives isolation, flexibility and convenience.
- **Contiguous allocation** suffers **external fragmentation**; **paging** removes it at the price of **internal fragmentation**.
- Translation: `page = addr // size`, `offset = addr mod size`, `physical = frame × size + offset`; entries also hold present, permission, accessed and dirty bits.
- **Multi-level page tables** only exist for the parts of the address space in use (4 levels of 9 bits for 48-bit addresses on x86-64).
- The **TLB** caches translations; EAT = hit × (t + m) + miss × (t + walk + m), so hit ratio is everything.
- **Sharing and copy-on-write** come free with per-process tables; **segmentation** survives as a software idea, **huge pages** cut TLB misses for big workloads.

## Go deeper

- [OSTEP — Address Spaces](https://pages.cs.wisc.edu/~remzi/OSTEP/vm-intro.pdf) — why the abstraction exists and its goals: transparency, efficiency, protection.
- [OSTEP — Paging: Introduction](https://pages.cs.wisc.edu/~remzi/OSTEP/vm-paging.pdf) — page tables, PTE bits and the memory traces that show the cost of translation.
- [OSTEP — Paging: Faster Translations (TLBs)](https://pages.cs.wisc.edu/~remzi/OSTEP/vm-tlbs.pdf) — TLB hits and misses, locality, and context switches.
- [OSTEP — Paging: Smaller Tables](https://pages.cs.wisc.edu/~remzi/OSTEP/vm-smalltables.pdf) — multi-level tables with worked address splits.
- [Linux kernel docs — Page Tables](https://docs.kernel.org/mm/page_tables.html) — how Linux represents the multi-level tree.
- [Linux kernel docs — Transparent Hugepage Support](https://docs.kernel.org/admin-guide/mm/transhuge.html) — the `enabled` settings and when huge pages help.

**Next:** [lesson 08 — Virtual memory](08_virtual_memory.md).
