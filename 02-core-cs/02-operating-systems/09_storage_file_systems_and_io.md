# Storage, file systems and I/O — from disk blocks to `epoll`

**02 · Core CS › Operating systems · Lesson 09** · ~110 min · Level: Core · Prerequisites: [lesson 01 — What an OS does](01_what_an_os_does.md), [lesson 07 — Memory management](07_memory_management.md), [lesson 08 — Virtual memory](08_virtual_memory.md) · updated: 2026-11-20

## What you'll learn

- Compare **hard disks and SSDs**: how each stores data, why random access is slow on one and cheap on the other, and what that means for software.
- Explain **inodes, directories, hard links and symbolic links**, and read `ls -i` and `stat`.
- Explain how **journaling** keeps a file system consistent after a crash.
- Describe the **page cache**, **write-back** and what `fsync` guarantees.
- Choose among the **I/O models**: blocking, non-blocking, multiplexing (`select`, `poll`, `epoll`) and asynchronous (`io_uring`).
- Use **memory-mapped files** (`mmap`) and say when they help.

## Big picture

A library has shelves (the disk), a card catalogue that says where each book is (the file system's metadata), a trolley of recently used books near the desk (the page cache) and a librarian who fetches books while you read something else (asynchronous I/O). Programs see only "open a file, read some bytes"; everything else is the OS's job.

| Layer | What it gives you | This lesson |
|---|---|---|
| Application | `open`, `read`, `write`, `close` on **files** | I/O models, `mmap` |
| **VFS** (virtual file system) | one interface for many file systems | |
| **File system** (ext4, XFS, btrfs, NTFS…) | files, directories, names, permissions on top of blocks | inodes, links, journaling |
| **Page cache** | recently used file data kept in RAM | write-back, `fsync` |
| **Block layer and driver** | requests for numbered blocks, queued and ordered | schedulers |
| **Device** | magnetic platters or flash chips | HDD versus SSD |

Where it shows up: databases (their write-ahead logs and `fsync` calls are this lesson's journaling and durability ideas), ML data pipelines (random reads from a dataset on a network disk versus local NVMe), and containers (volumes and overlay file systems, [lesson 10](10_os_for_data_and_ml_engineers.md)).

## 1. Disks: HDD versus SSD

**Hard disk drive (HDD).** Spinning magnetic platters, an arm that moves a head over the right **track** (**seek**), then waits for the right sector to rotate under it (**rotational latency**). Typical numbers: a seek of 3 to 10 ms and a half rotation of 2 to 4 ms at 7,200 rpm. Streaming data off the platter, sequential, is fast (100 to 250 MB/s); jumping around, random, is catastrophically slower (about 100 operations per second).

**Solid-state drive (SSD).** Flash memory chips and a controller. No moving parts, so no seek: a random read costs roughly 50 to 150 µs (NVMe), and many requests can run in parallel across chips. But flash has its own rules:

- You can **write** only to an erased cell; erasing works on big **erase blocks** (hundreds of KB to MB), while reading and writing use smaller **pages** (4 to 16 KB).
- So the controller maps logical to physical blocks (the **flash translation layer**, FTL), writes updates elsewhere and cleans up old copies later (**garbage collection**). One logical write can cause several physical writes: **write amplification**.
- Each cell survives a limited number of erase cycles (**wear**), so the controller spreads writes out (**wear levelling**). The OS tells the SSD which blocks are no longer used with **TRIM** (`fstrim`), so garbage collection has less to copy.

| | **HDD** | **SSD (NVMe)** |
|---|---|---|
| Random read latency | ~5–15 ms | ~0.05–0.15 ms (typical orders of magnitude) |
| Sequential throughput | 100–250 MB/s | 1–7 GB/s |
| Random access vs sequential | 100× or more slower | a few times slower |
| Parallelism | one arm: queue depth barely helps | deep queues, many requests in flight |
| Failure and wear | mechanical failure | write endurance, firmware |
| Price per TB | lower | higher (as of November 2026 the gap has narrowed, but HDD is still cheaper for bulk storage) |

The OS can ask which kind it has. On this machine (Linux 7.0.0) the `ROTA` ("rotational") column of `lsblk` says:

```text
NAME    ROTA TYPE    SIZE
disk0      0 disk  476.9G
```

**What just happened:** `ROTA 0` means non-rotational: an SSD (here NVMe). Linux uses this flag to choose the I/O scheduler; on this disk `/sys/block/<dev>/queue/scheduler` shows `[none]`, i.e. no reordering at all, since an NVMe drive's controller does its own scheduling. On rotational disks the kernel sorts requests to reduce seeking (older "elevator" algorithms; now `mq-deadline`, `bfq`).

**Consequence for software.** On HDDs, the design goal was *avoid seeks*: sequential layouts, B-trees with big pages, log-structured writes. SSDs relaxed this, but sequential access and large blocks still win, and **append-only, log-structured designs** (databases' write-ahead logs, LSM trees) remain popular because they turn random writes into sequential ones that flash also likes.

## 2. Files, inodes and directories

A file system turns "a pile of numbered blocks" into **named, growing files**. Each file is described by an **inode** (index node), a small record that holds everything about the file **except its name**:

- type (regular file, directory, symbolic link, device, socket…);
- owner, group, permission bits;
- size, **link count**, timestamps (access, modification, status change);
- where its data is: a list of blocks, or on modern file systems a list of **extents** (a start block and a length, so a large file needs few entries).

A **directory** is just a special file whose content is a table of `(name, inode number)` pairs. The file's name lives **in the directory**, not in the file. Opening `/home/learner/notes.txt` walks the path: read the root directory, find `home`'s inode, read that directory, find `learner`, and so on to the inode of `notes.txt`; permissions are checked along the way. This is also why **renaming a file within one file system is instant** (change one directory entry) and why a directory's `x` permission is needed to open anything inside it.

```mermaid
flowchart LR
    D["Directory /docs: table of name and inode number"] -->|"report.txt, inode 3674"| I["Inode 3674: size, owner, mode, link count, block or extent list"]
    D -->|"copy.txt, inode 3674"| I
    I --> B["Data blocks on disk"]
```

### Hard links and symbolic links

A **hard link** is a second directory entry for the *same inode*. A **symbolic (soft) link** is a tiny separate file whose content is a path. A real experiment in a scratch directory on ext4 (the file contains "hello"; owner names removed):

```text
$ echo hello > a.txt; ln a.txt hard.txt; ln -s a.txt soft.txt; ls -li
3674 -rw-rw-r-- 2 learner learner 6 Nov 20 21:36 a.txt
3674 -rw-rw-r-- 2 learner learner 6 Nov 20 21:36 hard.txt
3675 lrwxrwxrwx 1 learner learner 5 Nov 20 21:36 soft.txt -> a.txt

$ stat -c 'inode=%i links=%h size=%s blocks=%b type=%F' a.txt soft.txt
inode=3674 links=2 size=6 blocks=8 type=regular file
inode=3675 links=1 size=5 blocks=0 type=symbolic link
```

**What just happened:** `a.txt` and `hard.txt` have the **same inode number (3674)** and a **link count of 2**: they are two names for one file, and neither is "the original". `soft.txt` has its own inode (3675), type `l`, size 5, which is the length of the text `a.txt` stored in it (the path it points to), and it uses 0 blocks, because a short path is stored in the inode itself. The 6-byte file occupies `blocks=8`: eight 512-byte units = **one 4 KiB block**: the smallest allocation unit, an example of internal fragmentation ([lesson 07](07_memory_management.md)).

| | **Hard link** | **Symbolic link** |
|---|---|---|
| What it is | another name for the same inode | a file containing a path |
| Survives deletion of the original name | **yes**: data stays until the link count reaches 0 and nobody has it open | no: it **dangles** |
| Across file systems | no (inode numbers are per file system) | yes |
| Directories | not allowed (to avoid cycles) | allowed |

`rm` removes a *name* (`unlink`): the inode and data are freed only when the **link count is zero and no process has the file open**. That is why deleting a huge log file that a running program still holds open does not give the disk space back, a common operations puzzle ([lesson 10](10_os_for_data_and_ml_engineers.md) shows how to find it with `lsof`).

### How much room: blocks and inodes

A file system has two separate budgets: **blocks** (data space) and **inodes** (number of files). It can run out of either, so a disk with free space can still say "No space left on device". On this machine's root file system:

```text
$ df -hT /
Filesystem                         Type  Size  Used Avail Use% Mounted on
/dev/mapper/ubuntu--vg-ubuntu--lv  ext4  466G  191G  251G  44%  /
$ df -i /
Filesystem                          Inodes   IUsed    IFree IUse% Mounted on
/dev/mapper/ubuntu--vg-ubuntu--lv 31055872 1474514 29581358    5% /
```

**What just happened:** this is an `ext4` file system on a logical volume, 44% full by space and 5% by inodes (about 1.5 million files out of 31 million). A file system with millions of tiny files, such as a naive dataset of one JSON file per sample, can exhaust inodes long before space.

## 3. Crash consistency and journaling

Creating a file touches several structures: the inode, the directory entry, the free-space bitmap, the data blocks. A power cut **between** these writes leaves the file system **inconsistent**: for example, a directory entry pointing to an inode that was never written, or blocks marked used that no file owns.

The old fix was `fsck`, a full scan of the disk after a crash, which takes minutes to hours on a big disk. The modern fix is a **journal** (a write-ahead log, the same idea databases use):

1. **Journal write:** write a description of the planned changes (a transaction) to a dedicated log area.
2. **Commit:** write a commit record, and make sure it reached the disk.
3. **Checkpoint:** apply the changes to their real places.
4. **Free:** mark the journal entry as done.

After a crash, the file system replays committed transactions and discards uncommitted ones, in seconds. Either the whole change happened or none of it.

| Journal mode (ext4) | What is logged | Safety | Speed |
|---|---|---|---|
| `data=journal` | metadata **and** file data | strongest | slowest (data written twice) |
| `data=ordered` (default) | metadata only, but data is written **before** the metadata commit | no stale data after a crash | good |
| `data=writeback` | metadata only, no data ordering | metadata consistent, files may contain old garbage | fastest |

This machine runs ext4 in the default mode: `/proc/fs/ext4/<device>/options` lists `data=ordered`. Other designs avoid the journal: **copy-on-write** file systems (btrfs, ZFS, APFS) never overwrite live data, they write the new version elsewhere and flip a pointer atomically. And note what journaling does **not** promise: it protects the file system's **structure**; whether *your* data is on disk when `write` returns is a different matter (next section).

## 4. The page cache and `fsync`

Reading a disk block takes at least tens of microseconds; reading RAM takes about 100 nanoseconds. So the OS keeps recently used file data in RAM: the **page cache**. All ordinary reads and writes go through it (**buffered I/O**).

- **Read:** if the page is in the cache, copy it to the program (no disk access); if not, read it from disk (a major fault or a blocking read) and keep it. The kernel also **reads ahead**: when it sees sequential reading, it fetches the next blocks before they are asked for.
- **Write:** `write()` copies the data into a cache page, marks it **dirty** and **returns immediately**. A background flusher writes dirty pages to disk later (**write-back**): after a few seconds or when too many pages are dirty (limits such as `vm.dirty_ratio`). This makes writes fast and lets the OS merge many small writes into one disk operation.

The danger of write-back is that `write()` returning does **not** mean the data is on disk. A crash can lose recently written data. A program that needs durability must say so:

| Call | Guarantee |
|---|---|
| `write()` | data is in the page cache (and visible to other readers) |
| `fsync(fd)` | data **and metadata** of that file are on stable storage when it returns (or an error) |
| `fdatasync(fd)` | the data (and the metadata needed to read it) |
| `O_DIRECT` | bypass the page cache (databases that run their own cache use it) |
| `O_SYNC` | every `write` behaves as if followed by `fsync` |

(Also fsync the **directory** after creating or renaming a file if the name must survive a crash.) This is the reason databases are slow if you force every commit to disk and fast if they **group commit**: one `fsync` for many transactions.

The page cache is why free memory looks "low" on a healthy Linux system. On this machine, `free -h` (Linux 7.0.0):

```text
               total        used        free      shared  buff/cache   available
Mem:            30Gi        10Gi       9.8Gi       1.2Gi        11Gi        19Gi
Swap:          8.0Gi          0B       8.0Gi
```

**What just happened:** 11 GiB is `buff/cache`, mostly page cache holding files that were read before. It is not "used" in the sense that matters: the kernel gives it back at once if a program needs the memory, which is why `available` (19 GiB) is the number to read, not `free` (9.8 GiB). Re-reading a file that is in the cache is a memory copy: in a test, reading a 512 MiB file twice took about the same time each run (0.046 s) because the file had just been written and was fully cached already. To see the cold read you would have to drop the cache (`echo 3 > /proc/sys/vm/drop_caches` as root) or read a file the machine has not touched, which this lesson's demo could not do without root.

## 5. I/O models

A program that reads from a network socket or pipe must decide what to do while the data has not yet arrived. Four models:

```mermaid
flowchart TD
    Q["The program wants data that may not be ready"] --> B["Blocking: the call sleeps until data arrives"]
    Q --> N["Non-blocking: the call returns an error at once if nothing is ready, the program retries"]
    Q --> M["Multiplexing: ask the kernel which of many descriptors are ready, using select, poll or epoll"]
    Q --> A["Asynchronous: submit the request and be told when it is complete, using io_uring or POSIX AIO"]
```

| Model | How it works | Good for | Weakness |
|---|---|---|---|
| **Blocking** | `read()` sleeps (state Waiting) until data arrives | simple programs; one thread per connection | thousands of connections need thousands of threads |
| **Non-blocking** | the descriptor is set `O_NONBLOCK`; `read()` returns `EAGAIN` ("would block") at once | building block for the next models | polling in a loop burns CPU |
| **Multiplexing** (`select`, `poll`, `epoll`) | one call waits on *many* descriptors and returns the ready ones | servers with many mostly idle connections (the "C10K problem") | you still do the `read` yourself; poor for regular files |
| **Asynchronous** (`io_uring`, POSIX AIO, Windows IOCP) | submit "read this into that buffer", get a completion later | high-rate disk and network I/O | more complex API |

### Non-blocking and `epoll`, running

Three socket pairs stand in for three connections; data arrives on two of them. Output (Python 3.14.4, Linux 7.0.0):

```text
non-blocking recv on empty socket -> BlockingIOError
ready: [(1, b'hello'), (2, b'world!')]
poll returned immediately: True
poll with nothing ready, timeout 0.2 -> [] after 0.2 s
```

**What just happened:** with `setblocking(False)`, reading an empty socket raised `BlockingIOError` (the `EAGAIN` error) instead of sleeping. After registering all three sockets with an `epoll` object, one call to `ep.poll()` returned only the **two that had data** (connections 1 and 2) and immediately; with nothing ready, the call slept for the 0.2 s timeout and returned an empty list. One thread can serve thousands of connections this way: it sleeps in `epoll_wait`, wakes, handles only the ready ones, and sleeps again.

**How they differ.** `select` and `poll` take the full list of descriptors on every call, and the kernel scans all of them: cost grows with the *number watched*. `epoll` (Linux; `kqueue` on BSD and macOS; IOCP on Windows) keeps the interest list inside the kernel and returns **only the ready ones**, so cost grows with the number *ready*. It is what **nginx**, **Node.js** (libuv), Python's **`asyncio`** (through `selectors`), and Redis build their event loops on.

**Asynchronous I/O on Linux: `io_uring`.** Multiplexing tells you a descriptor is *ready*; you still make a system call to do the read. `io_uring` (since Linux 5.1, 2019) gives the program two **ring buffers** shared with the kernel: a submission queue to put requests in, a completion queue to read results from. Many operations can be submitted with one system call or none (kernel polling), and it works for regular files as well as sockets. It is fast and widely used by databases and storage systems, and has also been a source of security bugs: some container platforms disable it, and kernels since 6.6 provide the `kernel.io_uring_disabled` setting (on this machine it is `0`: enabled). As of November 2026, it is the fastest-growing but still not the universal choice: most applications use `epoll` through a library.

**Regular files do not work with `epoll`**: a file is always "ready" as far as `epoll` is concerned, even if reading it blocks on a disk read. That is why async frameworks run file I/O in a **thread pool** ([lesson 03](03_threads_and_concurrency_basics.md)) or use `io_uring`.

## 6. Memory-mapped files (`mmap`)

Instead of `read()` into a buffer, a program can ask the kernel to **map a file into its address space**. The file's pages then appear as ordinary memory. Nothing is read at map time: the first access to a page faults and the kernel loads it from the page cache ([lesson 08](08_virtual_memory.md): demand paging). A demo (Python 3.14.4):

```text
mmap len 8197 bytes 8192..8197: b'hello'
file now starts: b'xyzAA'
```

**What just happened:** a file of 8,197 bytes was mapped; slicing the mapping read bytes from the file with no `read` call; assigning to `m[0:3]` wrote into the **page cache**, and after `flush()` reading the file the normal way showed the change (`xyz` then the old `AA`).

| `mmap` helps | `mmap` hurts |
|---|---|
| random access to a big read-mostly file (an index, a dataset, model weights); the OS decides what stays in memory | each first touch is a page fault (minor if cached, major if not) |
| several processes mapping the same file **share** the same physical pages | I/O errors appear as signals (`SIGBUS`), not return codes |
| no copy between kernel and user buffers | a file shrinking under a mapping causes crashes |
| the kernel does the caching, so no second cache in your program | on a slow disk, page faults stall threads unpredictably |

Libraries that use it: NumPy (`np.memmap`), PyTorch and safetensors for loading weights, SQLite (optional), LMDB, Apache Arrow. For a 100 GB dataset that does not fit in RAM, `mmap` lets you index into it as if it were an array, and the page cache keeps the hot part resident.

## Visualize it

The journey of one `write()` and one `fsync()`:

```mermaid
sequenceDiagram
    participant P as Program
    participant K as Kernel page cache
    participant F as Flusher thread
    participant D as Disk
    P->>K: write(fd, data)
    K-->>P: returns at once, page is dirty
    Note over K,D: data is only in RAM, a crash now loses it
    P->>K: fsync(fd)
    K->>D: write dirty pages and journal commit
    D-->>K: done
    K-->>P: fsync returns, data is durable
    F->>D: otherwise: periodic write-back of dirty pages
```

**Reading the diagram:** the time between "returns at once" and "durable" is the window in which a power cut loses data. `fsync` closes that window for one file, at the cost of waiting for the disk (milliseconds on a hard disk, tens to hundreds of microseconds on a good SSD, longer for cheap flash that must really flush its cache). The background flusher closes the window eventually, typically within about 30 seconds, without your asking.

## Common mistakes

- **Believing `write()` means "saved".** It means "in the page cache". Call `fsync` (and fsync the directory for new or renamed files) when a crash must not lose the data, or use a database or a library that does it.
- **Thinking the file name is in the file.** Names are directory entries. Several names can point to one inode, and `rm` removes only one of them.
- **Deleting a big file and expecting the space back.** If a process still has it open, the inode and blocks stay until it closes the file. Find it with `lsof +L1`, then restart or truncate the process's file.
- **Running out of inodes with plenty of free space.** Millions of tiny files exhaust the inode table. Check `df -i`; store small samples in shards or archive formats (tar, Parquet, WebDataset, SQLite).
- **Using a hard link across file systems or for a directory.** Not possible; use a symbolic link.
- **Reading `free` as "memory left".** Page cache is counted as used by naive tools; read the `available` column.
- **Treating `epoll` as a way to read files faster.** It tells you about sockets and pipes; regular files are always "ready". Use threads or `io_uring` for disk.
- **One thread per connection by habit.** It works for hundreds, not for tens of thousands (stack memory, scheduling, context switches). Use an event loop or a thread pool.
- **Benchmarking disk speed with a warm cache.** Reading a file you just wrote measures RAM. Use `O_DIRECT`, a file much bigger than RAM, or drop caches (as root, on a test machine).
- **Assuming journaling protects your data.** It protects the file system's structure. Application-level consistency (a config file replaced atomically, a database commit) needs write-to-temp, `fsync`, then `rename`.

## Interview corner

**Q1. What is an inode, and what does it contain?**

<details><summary>Answer</summary>

An inode is the file system's record for one file: its type, owner, permissions, size, timestamps, link count and the location of its data (block pointers or extents). It does **not** contain the name: names live in directory entries that map a name to an inode number. Because of this, a file can have several names (hard links), and renaming only edits a directory.
</details>

**Q2. Hard link versus symbolic link?**

<details><summary>Answer</summary>

A hard link is another directory entry pointing to the same inode, so the data survives until the last link is removed and the link count reaches zero (and no process has it open); it cannot cross file systems or point to a directory. A symbolic link is a separate small file holding a path; it can cross file systems and point to directories, but it dangles if the target is removed.
</details>

**Q3. Why does a file system need a journal? How does it work?**

<details><summary>Answer</summary>

Creating or changing a file updates several on-disk structures, and a crash between those writes leaves them inconsistent. With journaling the planned changes are first written to a log and a commit record is written; only then are the changes applied in place. After a crash the system replays committed transactions and ignores incomplete ones, so recovery takes seconds instead of a full `fsck` scan. Modes such as ext4's `ordered` trade off whether file data is also protected.
</details>

**Q4. What is the page cache and what are the risks of write-back caching?**

<details><summary>Answer</summary>

The page cache keeps recently used file data in RAM so repeated reads avoid the disk, and it buffers writes, returning from `write()` as soon as the data is in memory and writing it to disk later in larger batches. The risk is that a crash or power loss can lose data that was "written" but not flushed. Applications that need durability call `fsync` or `fdatasync` (and sync the directory), or open the file with `O_SYNC`/`O_DIRECT`.
</details>

**Q5. Compare blocking, non-blocking, multiplexed and asynchronous I/O.**

<details><summary>Answer</summary>

Blocking: the call sleeps until it can complete; simple, one thread per connection. Non-blocking: the call returns immediately with `EAGAIN` if it cannot complete; needs a retry strategy. Multiplexing (`select`/`poll`/`epoll`): one call waits on many descriptors and reports which are ready; the program then performs the (non-blocking) read; scales to tens of thousands of connections. Asynchronous (`io_uring`, IOCP): the program submits an operation and is notified when it has completed, with no readiness step; good for high-throughput disk and network I/O.
</details>

**Q6. Why is `epoll` better than `select`?**

<details><summary>Answer</summary>

`select` and `poll` pass the whole descriptor set to the kernel on every call and the kernel scans all of it (O(n) per call, with a hard limit of 1024 descriptors for `select`). `epoll` registers descriptors once in a kernel data structure and `epoll_wait` returns only the ready ones, so cost depends on the number of active descriptors, not the number watched. That is what makes event loops with tens of thousands of connections practical.
</details>

**Q7. When would you use `mmap` instead of `read`?**

<details><summary>Answer</summary>

For random access to a large, mostly read-only file (an index, a dataset, model weights), or when several processes share the same data: the kernel pages data in on demand, avoids an extra copy, and shares physical pages across processes. Avoid it when I/O errors must be handled gracefully (they arrive as `SIGBUS`), when the file may shrink, or for strictly sequential streaming, where `read` with read-ahead is just as fast and more predictable.
</details>

## Exercises

### Exercise 1 — name the structure (easy)

You run `ln report.txt backup.txt` and then `rm report.txt`. Can you still read the data through `backup.txt`? What if you had used `ln -s` instead?

<details><summary>Solution</summary>

With the **hard link**, yes: both names pointed to the same inode; removing one name lowers the link count from 2 to 1, and the data stays. With the **symbolic link**, no: `backup.txt` holds the path `report.txt`, which no longer exists, so it dangles and opening it fails with "No such file or directory".
</details>

### Exercise 2 — link counts (easy)

A directory `proj` contains two subdirectories, `src` and `docs`, and one file. On ext4, what is the link count of `proj`, and why?

<details><summary>Solution</summary>

**4**: `proj` is named in its parent directory (1), has its own `.` entry (2), and each of the two subdirectories has a `..` entry pointing back (2 more) = 4. Plain files inside do not add to it. (A directory's link count is 2 plus its number of subdirectories.)
</details>

### Exercise 3 — durable write (medium)

A program writes a new config file by opening `config.json` with truncation and writing the new content. The machine loses power halfway. What can go wrong and how would you write the file safely?

<details><summary>Solution</summary>

Truncating destroys the old content immediately, and the new content may only be partly written when power fails: the result can be an empty or half-written file with no old version to fall back to. Safe pattern: write the new content to a **temporary file in the same directory**, `fsync` that file, **`rename`** it over `config.json` (rename is atomic on the same file system: readers see the old or the new file, never a mix), then `fsync` the directory so the rename itself is durable.
</details>

### Exercise 4 — choose the I/O model (medium)

For each, name a suitable model and give a reason: (a) a script that downloads one file; (b) a chat server holding 50,000 mostly idle connections; (c) a database engine issuing hundreds of thousands of random reads per second to NVMe.

<details><summary>Solution</summary>

(a) **Blocking**: one connection, nothing else to do, simplest code. (b) **Multiplexing with `epoll`** in an event loop (or a framework that uses it): one or a few threads wait on all connections and handle only the active ones. (c) **Asynchronous I/O (`io_uring`)** or many threads with direct I/O: deep queues are needed to keep an NVMe drive busy, and batching submissions cuts system-call overhead.
</details>

### Exercise 5 — inode or block? (hard)

A server reports "No space left on device" while `df -h` shows 60% free. Give two possible causes, and the command that tells them apart.

<details><summary>Solution</summary>

(1) **Out of inodes:** millions of tiny files used every inode; `df -i` shows `IUse%` at 100%. Fix: delete or archive small files, or recreate the file system with more inodes. (2) **Disk quota or a reserved-space or per-directory limit**, or space held by **deleted files that are still open** (`df` counts it as used, but `du` does not see it: `lsof +L1`). Also possible: the underlying thin-provisioned volume is full. The tell-tale commands: `df -i` (inodes), `df -h` against `du -sh /` (the difference points at deleted-but-open files), and `lsof +L1`.
</details>

### Exercise 6 — design: a data loader (hard)

An ML training job reads 2 million small image files from a network disk and the GPU sits idle 70% of the time. Propose three changes, citing the concepts of this lesson.

<details><summary>Solution</summary>

1. **Pack the small files into large shard files** (tar, Parquet, WebDataset): sequential reads of big blocks instead of millions of random metadata lookups and tiny reads; far fewer inodes and directory lookups.
2. **Copy the dataset to local NVMe** (or let the page cache hold it): a second epoch then reads from RAM; ensure RAM exceeds the dataset or use `mmap` so hot pages stay cached.
3. **Overlap I/O with compute:** several loader worker processes or threads with prefetching (the GPU computes batch *n* while batch *n + 1* is read); with network storage use more parallel requests, since the latency is high but bandwidth is not the limit.
Measure first: `iostat`, `vmstat` (`wa`, `bi`), and per-step time spent waiting for data.
</details>

## Recap

- An **SSD** has no seek, so random reads are cheap, but flash must be erased in big blocks (write amplification, TRIM, wear); an **HDD** is fast only when sequential.
- A file is an **inode** (metadata, link count, block or extent list); a **directory** maps names to inode numbers; **hard links** share an inode, **symbolic links** hold a path.
- A **journal** makes multi-step metadata updates atomic, so recovery after a crash takes seconds; it protects structure, not necessarily your data.
- The **page cache** makes reads fast and writes asynchronous (**write-back**); only **`fsync`** guarantees durability.
- **I/O models:** blocking, non-blocking, multiplexing (**`epoll`**, cost proportional to ready descriptors) and asynchronous (**`io_uring`**); regular files need threads or `io_uring`.
- **`mmap`** maps a file into memory with demand paging, ideal for large read-mostly data shared by processes.

## Go deeper

- [OSTEP — Hard Disk Drives](https://pages.cs.wisc.edu/~remzi/OSTEP/file-disks.pdf) — seek, rotation and transfer with a model you can calculate with.
- [OSTEP — Flash-based SSDs](https://pages.cs.wisc.edu/~remzi/OSTEP/file-ssd.pdf) — the flash translation layer, garbage collection and wear levelling.
- [OSTEP — File System Implementation](https://pages.cs.wisc.edu/~remzi/OSTEP/file-implementation.pdf) — inodes, directories, allocation and caching in a very-simple file system.
- [OSTEP — Crash Consistency: FSCK and Journaling](https://pages.cs.wisc.edu/~remzi/OSTEP/file-journaling.pdf) — why files get corrupted by crashes and how the journal fixes it.
- [Linux man page — epoll(7)](https://man7.org/linux/man-pages/man7/epoll.7.html) — the interface, edge-triggered versus level-triggered, and the reasons it scales.
- [Linux man page — io_uring(7)](https://man7.org/linux/man-pages/man7/io_uring.7.html) — the submission and completion rings in the kernel's own words.

**Next:** [lesson 10 — OS for data and ML engineers](10_os_for_data_and_ml_engineers.md).
