# What an operating system does — the layer between your programs and the hardware

**02 · Core CS › Operating systems · Lesson 01** · ~75 min · Level: Core · Prerequisites: [Python basics — files and I/O](../../01-python/01-basics/12_files_and_io.ipynb) · updated: 2026-11-13

## What you'll learn

- Explain what an **operating system (OS)** is for: abstraction, resource sharing and protection.
- Distinguish the **kernel** from the programs that run on top of it, and **kernel mode** from **user mode**.
- Trace a **system call** from your code, through a library, into the kernel and back, and read real `strace` output.
- Explain what an **interrupt**, an **exception** and a **trap** are and why the OS cannot work without them.
- Describe in order what happens at **boot**, from power button to a login prompt.
- Use the **essential Linux shell** commands (files, pipes, redirection, exit codes, processes) that the rest of this track assumes.

## Big picture

Imagine a large apartment building. The tenants (your programs) want water, electricity, a postbox and some quiet. They do not dig their own wells or wire their own cables. A **building manager** owns the pipes and the fuse box, hands each tenant a flat and a key, makes sure nobody breaks into someone else's flat, and answers the doorbell when something needs attention.

The operating system is that building manager for a computer. It stands between programs and the hardware (CPU, memory, disk, network card) and does three jobs:

| Job | What it means | Example |
|---|---|---|
| **Abstraction** | Hide ugly hardware behind clean interfaces | You write to a *file*; you never talk to disk sectors |
| **Resource management** | Share a few CPUs, a little RAM and one disk between many programs | Twelve cores run hundreds of processes in turn |
| **Protection** | Stop one program from reading, corrupting or crashing another or the system | A bug in your script cannot overwrite the browser's memory |

Everything else in this track is one of these three jobs in detail: **processes and threads** (lessons 02–03) are the abstraction of "a running program", **scheduling and synchronization** (04–05) manage the CPU, **memory** and **file systems** (later lessons) manage RAM and disks, and **containers** are protection pushed further. This lesson builds the vocabulary — kernel, system call, interrupt, boot — that every later lesson uses.

Note on scope: the demos below were run on **Linux, kernel 7.0.0-42-generic, Python 3.14.4**, on a 12-core laptop. Output on your machine will differ in numbers (process ids, timings) but not in structure. Home paths and ids are replaced by placeholders.

## 1. What is the kernel, and what is not the OS?

People use "operating system" for several things. The precise pieces are:

- The **kernel**: the core program that is always loaded, runs with full hardware access and implements processes, memory management, file systems, device drivers and networking. Linux is, strictly speaking, *only* a kernel.
- **System libraries** (like the C library, `glibc`) that wrap the kernel's interface in functions.
- **System programs**: shells (`bash`), `ls`, `ps`, the init system (`systemd`), the window system.
- **Applications**: your browser, your Python scripts.

A "Linux distribution" (Ubuntu, Fedora, Debian) bundles the Linux kernel with the libraries and programs around it. Android also uses the Linux kernel but a very different userspace.

Not all kernels are built the same way:

| Design | Idea | Examples | Trade-off |
|---|---|---|---|
| **Monolithic** | Everything (scheduler, file systems, drivers, network stack) runs inside one big kernel program in privileged mode | Linux, classic Unix, FreeBSD | Fast (calls are plain function calls) but a bug in a driver can crash the whole system |
| **Microkernel** | Kernel keeps only the bare minimum (address spaces, scheduling, message passing); drivers and file systems are ordinary user programs | Minix 3, seL4, QNX | More isolation and reliability, extra cost for message passing |
| **Hybrid** | A microkernel-like core with many services moved back into the kernel for speed | Windows NT family, macOS (XNU) | A compromise |

Linux is monolithic, but it can load and unload code at run time through **kernel modules** (for example, a driver for a new network card), so it is flexible without being a microkernel.

## 2. Two modes: user mode and kernel mode

If any program could touch any memory address or any device, one buggy or malicious program would break everything. So the CPU hardware itself has **privilege levels**. At minimum:

- **User mode**: the CPU refuses certain instructions (talking to devices, changing page tables, halting the machine) and refuses access to the kernel's memory. All your programs run here.
- **Kernel mode** (also called supervisor mode, or ring 0 on x86): everything is allowed. Only the kernel runs here.

A program that tries a forbidden instruction triggers a **fault**, and the kernel normally kills it. This is protection built into the chip, not a rule the program is asked to follow.

But a program must sometimes ask for privileged things — read a file, send a packet, get more memory. The only door is the **system call**: a special instruction that switches the CPU to kernel mode and jumps to a fixed entry point *chosen by the kernel*, not by the program. The kernel checks the request, does the work, and switches back to user mode.

```mermaid
flowchart TD
    A["Your code calls open or print"] --> B["C library function, in user mode"]
    B --> C["Load syscall number and arguments into registers"]
    C --> D["syscall instruction: CPU switches to kernel mode"]
    D --> E["Kernel entry point looks up the handler in the syscall table"]
    E --> F["Handler checks arguments and permissions"]
    F --> G["Kernel does the work, for example talks to the file system or disk"]
    G --> H["Return value placed in a register"]
    H --> I["CPU switches back to user mode"]
    I --> J["Library returns the result to your code"]
```

**Reading the diagram:** the dangerous step is the one in the middle. Everything above it is ordinary code you could have written; the `syscall` instruction is the *only* way to cross into the kernel, and the kernel, not the program, decides where it lands. That is why a program cannot trick the kernel into running arbitrary code with full privileges.

## 3. System calls you can actually see: `strace`

`strace` is a Linux tool that runs a program and prints every system call it makes. Here is the smallest possible program: the `echo` command printing one word. (`strace` here ran as an ordinary user; it needs no special rights for your own programs.)

```bash
$ strace -e trace=write /usr/bin/echo hello
write(1, "hello\n", 6hello
)                  = 6
+++ exited with 0 +++
```

**What just happened:** `-e trace=write` asks for only the `write` system call. `echo` called `write(1, "hello\n", 6)`: write to **file descriptor 1** (standard output; see section 6) these **6 bytes**, and the kernel answered **6**: "6 bytes written". The stray `hello` in the middle is the program's own output interleaved with strace's line, because both print to the same terminal. Every `print` you ever wrote ends in this call.

Now Python reading a small file. The script is `f = open('f.txt'); d = f.read(); print(d, end=''); f.close()`:

```bash
$ strace -e trace=openat,read,write,close python3 -c "..." 2>&1 | grep -A8 f.txt
openat(AT_FDCWD, "f.txt", O_RDONLY|O_CLOEXEC) = 3
read(3, "hi\n", 4)                      = 3
read(3, "", 1)                          = 0
close(3)                                = 0
write(1, "hi\n", 3hi
)                     = 3
+++ exited with 0 +++
```

**What just happened:** line by line:

1. `openat(..., "f.txt", O_RDONLY)` asks the kernel to open the file for reading. It returns **3**, a small integer called a **file descriptor**: the handle you must use in later calls. (0, 1 and 2 are already taken by standard input, output and error.)
2. `read(3, ..., 4)` asks for up to 4 bytes from descriptor 3 and gets 3 (`"hi\n"`).
3. A second `read` returns **0** bytes: the end of the file. That is how `read()` in Python knows to stop.
4. `close(3)` gives the descriptor back; `write(1, "hi\n", 3)` is the `print`.

One Python function call, `open(...)`, became several kernel requests. The kernel is the only code that touches the file system.

How many system calls does even a trivial program make? The `-c` flag counts them. For `cat` on that same small file (the system's `cat` here is the Rust *uutils* version, 0.10.0; GNU `cat` makes a different but similar set), trimmed to the top lines:

```bash
$ strace -c -S calls cat f.txt > /dev/null
% time     seconds  usecs/call     calls    errors syscall
------ ----------- ----------- --------- --------- ------------------
  1.62    0.000006           0        32           mmap
 16.71    0.000062           3        16           read
 12.94    0.000048           4        12         1 openat
  3.77    0.000014           1        11           close
...
100.00    0.000371           2       145         7 total
```

**What just happened:** printing three bytes took **145 system calls**, 7 of which returned an error (`openat` looking for a translation file that does not exist is one). Most of them happen before `main` runs: the kernel loads the program (`execve`), `mmap` maps the program and its libraries into memory, and the loader opens shared libraries. The whole thing took well under a millisecond (the `seconds` column sums to 0.37 ms of kernel time).

### What does a system call cost?

A system call is more expensive than a normal function call because the CPU must switch privilege levels and the kernel must validate arguments (and, on many CPUs, apply security mitigations). We can measure the difference from Python, with the caveat that each line also pays Python's own call overhead:

| Operation (500,000 repeats) | Time per call on this machine |
|---|---|
| `abs(-1)` (pure user-mode work) | ≈ 30 ns |
| `os.getppid()` (one very cheap system call) | ≈ 120 ns |
| `os.pread(fd, 1, 0)` (system call that reads from the page cache) | ≈ 280 ns |

Your numbers will differ, but the *ordering* will not: a system call costs several times a plain call, and one that touches a file costs more again. This is why programs read files in large chunks (4 KB to 1 MB) rather than one byte at a time: **fewer, bigger system calls**. ([Lesson 09](09_storage_file_systems_and_io.md) returns to this with buffering and the page cache.)

## 4. Interrupts, exceptions and traps

The kernel is not always running: most of the time a user program is. How does the kernel get control back? Through three kinds of events, all handled the same way: the CPU stops what it is doing, saves its place, and jumps to a kernel handler listed in a table.

| Event | Triggered by | Example | Synchronous? |
|---|---|---|---|
| **Interrupt** | Hardware, from *outside* the CPU | A key was pressed; the network card received a packet; the **timer** fired | No (can arrive at any instruction) |
| **Exception / fault** | The running instruction itself went wrong | Divide by zero; access to an invalid address; a **page fault** ([lesson 08](08_virtual_memory.md)) | Yes |
| **Trap** (system call) | The program asks on purpose | The `syscall` instruction | Yes |

The most important interrupt is the **timer interrupt**. The hardware timer fires many times a second. When it does, the kernel runs, even if the user program is in an endless loop, and can decide to **preempt** it: give the CPU to someone else. Without it, a program that never made a system call could keep the CPU forever. This is the foundation of the scheduling lesson (04).

Linux counts interrupts per CPU in `/proc/interrupts`. These are the architecture-level counters from this machine (12 CPUs, up for about 7.5 days), summed over all CPUs:

| Name in `/proc/interrupts` | Meaning | Total since boot |
|---|---|---|
| `LOC` | Local timer interrupts | ≈ 1.0 billion |
| `CAL` | Function-call interrupts (one CPU asking another to run code) | ≈ 155 million |
| `RES` | Rescheduling interrupts (one CPU asking another to reschedule) | ≈ 14 million |
| `TLB` | TLB shootdowns (memory-mapping changes; [lesson 07](07_memory_management.md)) | ≈ 124 million |

**What just happened:** about one billion timer interrupts in 646,000 seconds is roughly 1,560 per second for the machine, or about 130 per CPU per second. The kernel was interrupted that often just to keep time and give other programs a turn. (Linux can skip the timer on idle CPUs, so the rate varies with load.)

The sequence for an interrupt, step by step:

```mermaid
sequenceDiagram
    participant P as User program
    participant C as CPU
    participant K as Kernel handler
    participant D as Device
    P->>C: executing instructions in user mode
    D->>C: interrupt signal, for example a packet arrived
    C->>C: save program counter and registers, switch to kernel mode
    C->>K: jump to the handler listed for this interrupt
    K->>D: read the data, acknowledge the device
    K->>C: return from interrupt
    C->>P: restore registers, resume exactly where it stopped
```

**What just happened:** from the program's point of view nothing happened — it resumes at the very next instruction, with all its registers intact. That "invisible pause" is what lets the OS share one CPU among many programs. (Kernels split real work: the handler does the minimum, and the rest happens later in a deferred "bottom half" so that interrupts stay quick.)

## 5. Boot: from power button to login

Before the OS runs, something has to load it. The order on a typical modern PC:

```mermaid
flowchart TD
    A["Power on"] --> B["Firmware: UEFI or BIOS<br/>tests hardware, finds a boot device"]
    B --> C["Bootloader: for example GRUB<br/>loads kernel and initial RAM disk"]
    C --> D["Kernel starts<br/>sets up memory, CPUs, drivers"]
    D --> E["Kernel starts the first process, PID 1<br/>for example systemd"]
    E --> F["Init starts services<br/>network, logging, login"]
    F --> G["Login prompt or desktop"]
```

1. **Firmware** (UEFI on modern machines) runs from flash memory, checks the hardware and looks for something to boot.
2. The **bootloader** (such as GRUB) is a small program that knows how to read a disk. It loads the **kernel** image and an **initial RAM disk** (a minimal temporary file system holding the drivers needed to reach the real disk).
3. The **kernel** initialises memory management, starts the other CPU cores, finds devices and mounts the root file system.
4. The kernel creates **process 1**, the **init** process, then does nothing but serve it. Every other process is, directly or indirectly, a descendant of PID 1.
5. Init (**systemd** on most distributions) starts the background services and finally the login screen.

You can see the end of this chain on a running system:

```bash
$ ps -p 1 -o pid,comm
    PID COMMAND
      1 systemd

$ systemd-analyze
Startup finished in 6.709s (firmware) + 3.242s (loader) + 15.413s (kernel) + 9.526s (userspace) = 34.891s
```

**What just happened:** PID 1 is `systemd`, started by the kernel. `systemd-analyze` splits this laptop's last boot into four stages that match the list above: firmware, loader (bootloader), kernel (this one includes waiting for the disk to unlock) and userspace (init and services). The point is not the numbers (yours will differ) but that boot is a chain in which each stage loads a bigger, smarter one.

## 6. Essential Linux shell

The rest of the track and most ML/data work happen in a **shell**: a program that reads a line you type, finds the program you named and asks the kernel to run it. Learn these once and you will use them for years.

| You want to | Command | Notes |
|---|---|---|
| list files | `ls -l` | `-l` long format, `-a` hidden files |
| see where you are / move | `pwd`, `cd dir` | `cd` is a *shell builtin*, not a program (see below) |
| show a file | `cat f`, `head -n 5 f`, `tail -f f` | `tail -f` follows a growing log |
| count | `wc -l f` | lines (`-w` words, `-c` bytes) |
| search text | `grep pattern f` | `-i` ignore case, `-r` recurse, `-c` count |
| sort / count unique | `sort f`, `uniq -c` | `uniq` only collapses *adjacent* equal lines |
| list processes | `ps -o pid,ppid,stat,comm` | [lesson 02](02_processes.md) uses it a lot |
| permissions | `ls -l`, `chmod`, `chown` | the first column is the permission string |

Standard streams and **pipes**: every process starts with three open descriptors: **0** standard input, **1** standard output, **2** standard error. The shell can rewire them: `>` sends descriptor 1 to a file, `2>` sends descriptor 2, `|` connects one program's output to the next one's input.

```bash
$ cat fruits.txt            # six lines: apple banana apple cherry banana apple
$ sort fruits.txt | uniq -c | sort -rn
      3 apple
      2 banana
      1 cherry
$ grep -c apple fruits.txt
3
$ grep -x banana fruits.txt > out.txt
$ cat out.txt
banana
banana
$ ls nothing
ls: cannot access 'nothing': No such file or directory
$ echo "exit code: $?"
exit code: 2
```

**What just happened:** the first pipeline has three programs, each running as its own process, connected by kernel pipes: `sort` brings equal lines together, `uniq -c` counts runs of equal lines, the final `sort -rn` orders by that count, descending. `grep -c` counted 3 lines. `>` redirected the matching lines to a file instead of the screen. The failing `ls` wrote its message to descriptor **2** (standard error), which is why the message is still printed when you redirect only descriptor 1. Finally `$?` holds the **exit code** of the previous command: **0 means success**, anything else means failure (here 2). Scripts and CI systems rely on this convention.

Two more facts that explain surprising behaviour:

- `type ls cd` reports `ls is hashed (/usr/bin/ls)` and `cd is a shell builtin`. `ls` is a program the shell finds by searching the directories in the `PATH` variable; `cd` must be built into the shell because a child process could not change the *parent's* current directory (lesson 02).
- Permissions are enforced by the kernel on every `open`: `ls -ld /root` shows `drwx------` (only the owner may enter), and an ordinary user reading `/root/x` gets `Permission denied`. That is protection (section 2) applied to files.

## Visualize it

The whole lesson on one picture: three layers separated by two boundaries.

```mermaid
flowchart TD
    subgraph U["User mode: unprivileged, protected from each other"]
        A1["Your Python script"]
        A2["Browser"]
        A3["Shell and ls"]
    end
    L["System libraries, for example the C library"]
    SC["System call interface: the only legal door, about 380 calls on x86-64 Linux"]
    subgraph K["Kernel mode: full privilege"]
        K1["Process and thread scheduler"]
        K2["Memory manager"]
        K3["File systems"]
        K4["Network stack"]
        K5["Device drivers"]
    end
    H["Hardware: CPU, RAM, disk, network card, timer"]
    A1 --> L
    A2 --> L
    A3 --> L
    L --> SC
    SC --> K1
    SC --> K2
    SC --> K3
    SC --> K4
    K3 --> K5
    K4 --> K5
    K5 --> H
    H -. "interrupts" .-> K5
```

**Reading the diagram:** requests travel *down* through system calls; events from hardware travel *up* as interrupts (the dotted arrow). Programs never touch the hardware row directly. The exact number of system calls depends on the kernel version and architecture (the Linux man page [syscalls(2)](https://man7.org/linux/man-pages/man2/syscalls.2.html) lists them all, for the current kernel).

## Common mistakes

- **"Linux is an operating system."** The name strictly refers to the kernel; distributions add the libraries and programs. In an interview, say "Linux kernel" when you mean the kernel.
- **Thinking a library call is a system call.** `printf`, `open()` in Python and `fopen` are library functions that *eventually* make system calls (`write`, `openat`). Libraries add buffering, so one `print` may cause zero or one `write`. Use `strace` to see the truth.
- **Calling a system call "as cheap as a function call".** It crosses a protection boundary and costs several times more (section 3). Reading a file one byte at a time in a loop is the classic result. Read in big chunks.
- **Confusing interrupts, exceptions and traps.** Interrupts come from devices (asynchronous), exceptions from the faulting instruction (synchronous, unintended), traps from deliberate instructions such as `syscall`. All three end in a kernel handler, which is why they are often taught together.
- **Believing a user program can disable interrupts or touch hardware.** Those instructions are privileged; trying them causes a fault and the process is killed. Only the kernel (and drivers inside it) may do so.
- **Forgetting that `0` is success in the shell.** `$?` of 0 means success and non-zero means failure — the opposite of "truthy" in most programming languages. Scripts use `&&`, `||` and `set -e` based on it.
- **Believing `sort | uniq -c` alone ranks things.** `uniq` only collapses adjacent duplicates, so you must `sort` first, then `sort -rn` to rank by the count.
- **Assuming a microkernel is always slower or a monolithic kernel always less safe.** These are trade-offs, not rankings; well-designed microkernels (seL4) are used where proof of correctness matters.

## Interview corner

**Q1. What is an operating system, and what are its main functions?**

<details><summary>Answer</summary>

Software that manages the hardware and provides services to programs. Main functions: process and CPU management, memory management, file systems and storage, device and I/O management, protection and security, and a user interface (shell or GUI). A compact answer: *abstraction* (files instead of disk sectors), *resource management* (sharing CPU and RAM) and *protection* (isolating programs from each other and from the kernel).
</details>

**Q2. What is the difference between user mode and kernel mode, and why do we need both?**

<details><summary>Answer</summary>

They are CPU privilege levels. In kernel mode all instructions and all memory are accessible; in user mode privileged instructions (I/O, changing page tables, halting) and kernel memory are forbidden and cause a fault. The split provides protection: a faulty or malicious application cannot corrupt the kernel or other programs. A mode switch happens on system calls, interrupts and exceptions; the program cannot choose where in the kernel it lands.
</details>

**Q3. What is a system call? Describe what happens when a program calls `read()`.**

<details><summary>Answer</summary>

A system call is the controlled interface by which a user program requests a kernel service. For `read(fd, buf, n)`: the library function puts the syscall number and arguments in registers and executes the `syscall` instruction; the CPU switches to kernel mode and jumps to the kernel's entry point; the kernel validates the descriptor and buffer, copies data from the page cache (or starts a disk read and blocks the process, letting another run), writes the result into the caller's buffer and returns the byte count; the CPU switches back to user mode and the library returns. A return of 0 means end of file; -1 means an error (with `errno` set).
</details>

**Q4. What is the difference between an interrupt, a trap and an exception?**

<details><summary>Answer</summary>

An interrupt is asynchronous and comes from hardware (timer, keyboard, network card). An exception (fault) is synchronous and caused by the executing instruction (divide by zero, invalid memory access, page fault). A trap is a deliberate synchronous event such as a system call or breakpoint. In all cases the CPU saves state, switches to kernel mode and runs the handler registered in a table (the interrupt descriptor table on x86); afterwards the program either resumes, is retried (page fault) or is killed.
</details>

**Q5. Why does the OS need a timer interrupt?**

<details><summary>Answer</summary>

To regain control from a running program. If the kernel only ran when programs made system calls, a program in an endless loop would own the CPU forever. The timer interrupt forces entry into the kernel periodically, so the scheduler can preempt the running process (preemptive multitasking) and the kernel can keep time.
</details>

**Q6. Monolithic kernel versus microkernel?**

<details><summary>Answer</summary>

A monolithic kernel (Linux) runs the scheduler, memory manager, file systems, drivers and network stack all in kernel mode in one address space: fast, but a driver bug can crash everything. A microkernel keeps only minimal mechanisms (address spaces, scheduling, IPC) in the kernel and runs drivers and servers as user processes: more robust and easier to verify, but pays for message passing and context switches. Hybrids (Windows NT, macOS) mix the two. Linux's loadable modules give monolithic kernels some flexibility.
</details>

**Q7. What happens when you press the power button until a login prompt appears?**

<details><summary>Answer</summary>

Firmware (UEFI) initialises hardware and finds a boot device; the bootloader (GRUB) loads the kernel and an initial RAM disk; the kernel sets up memory, CPUs and drivers, mounts the root file system and starts PID 1 (init, such as systemd); init starts services and finally the login manager.
</details>

## Exercises

### Exercise 1 — name the mode (easy)

For each, say whether it runs in **user mode** or **kernel mode**: (a) a Python loop adding numbers; (b) the file system code that finds a file's data blocks; (c) the C library's `printf` formatting a string; (d) the handler for a keyboard interrupt.

<details><summary>Solution</summary>

(a) user; (b) kernel; (c) user (formatting is ordinary code; only the final `write` crosses into the kernel); (d) kernel.
</details>

### Exercise 2 — read the strace (easy)

You see this in an `strace` of a program: `openat(AT_FDCWD, "data.csv", O_RDONLY) = 3`, then `read(3, "id,name\n1,Asha\n", 4096) = 15`, then `read(3, "", 4096) = 0`. What file was opened, which descriptor refers to it, how many bytes did the first read return, and what does the second `read` tell you?

<details><summary>Solution</summary>

`data.csv`, descriptor **3**. The first read returned **15** bytes (the return value after `=`, not the 4096 requested). The second returned **0**, meaning end of file: no more data.
</details>

### Exercise 3 — why so many syscalls? (medium)

A script reads a 1 MB file with a loop calling `f.read(1)` on a file opened *unbuffered* (one system call per byte), and another reads it with a single `f.read()`. Roughly how many `read` system calls does each make, and why is the first slower even though it moves the same data? Use the numbers from section 3.

<details><summary>Solution</summary>

About 1,048,576 calls versus a handful (a few big reads, plus a final one returning 0). Using ≈ 280 ns per file-reading system call, the byte-wise loop spends roughly 0.3 s just crossing the user/kernel boundary, before Python's own per-iteration overhead; the single read crosses it a few times and copies the data once. The data moved is identical; the **per-call overhead** is what differs. (Python's normal buffered `open()` hides this by reading 8 KB or more at a time.)
</details>

### Exercise 4 — shell pipeline (medium)

You have a file `access.log` with one line per web request, whose first word is the client IP address. Write a one-line pipeline that prints the **three most frequent IPs** with their counts. Which command must come before `uniq -c`, and why?

<details><summary>Solution</summary>

```bash
cut -d' ' -f1 access.log | sort | uniq -c | sort -rn | head -n 3
```

`cut` takes the first space-separated field; `sort` puts equal IPs next to each other, which `uniq -c` requires because it only counts *adjacent* duplicates; the second `sort -rn` ranks by count, and `head -n 3` keeps the top three.
</details>

### Exercise 5 — design question: why not let programs call the disk directly? (hard)

A colleague proposes that, for speed, a database should be allowed to bypass the OS and talk to the disk controller directly in user mode. Give at least three problems with doing this on a general-purpose machine, and name one real technique that gets some of the speed benefit safely.

<details><summary>Solution</summary>

- **Protection:** a program with raw device access can read or overwrite any file of any user; the OS can no longer enforce permissions.
- **Sharing:** other programs also need the disk; without the OS arbitrating, requests collide and data is corrupted. Nothing keeps one program's blocks separate from another's.
- **Abstraction and portability:** the program would need a driver for every disk model, and would have to implement files, caching and recovery itself.
- **Safety of the whole machine:** a bug (or DMA to a wrong address) can overwrite kernel memory and crash the system.
- Safe alternatives: **direct I/O** (`O_DIRECT`) to skip the page cache while still going through the kernel; **io_uring**, which batches many I/O requests into shared queues and so cuts the number of system calls; and **kernel-bypass frameworks** (SPDK, DPDK), which give one program a device deliberately, with the IOMMU limiting what it can reach, in dedicated deployments.
</details>

## Recap

- An OS provides **abstraction**, **resource management** and **protection**; the **kernel** is its always-resident core, and Linux is a (monolithic) kernel.
- The CPU has **user mode** and **kernel mode**; only the kernel may run privileged instructions, enforced by hardware.
- A **system call** is the only door into the kernel: a special instruction, a numbered handler, validated arguments, a return value. It costs several times a function call, so make fewer, bigger calls.
- **Interrupts** (hardware), **exceptions** (a faulting instruction) and **traps** (system calls) all end in kernel handlers; the **timer interrupt** is what lets the OS take the CPU back.
- **Boot** is a chain: firmware → bootloader → kernel → PID 1 (init) → services → login.
- In the shell, descriptors **0/1/2** are stdin/stdout/stderr, `|` and `>` rewire them, and **exit code 0** means success.
- `strace` shows the system calls a program makes; use it whenever a program's behaviour is a mystery.

## Go deeper

- [OSTEP — A Dialogue on the Book and Introduction to Operating Systems](https://pages.cs.wisc.edu/~remzi/OSTEP/intro.pdf) — the free textbook's opening chapter on virtualisation, concurrency and persistence.
- [OSTEP — Limited Direct Execution](https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-mechanisms.pdf) — user/kernel mode, system calls, traps and the timer interrupt, explained step by step.
- [MIT 6.1810 — Operating System Engineering](https://pdos.csail.mit.edu/6.1810/) — the course (with the tiny xv6 kernel) where you can read a whole real kernel.
- [Linux man pages — syscalls(2)](https://man7.org/linux/man-pages/man2/syscalls.2.html) — the list of system calls the Linux kernel provides, and what changed in each version.
- [strace(1) manual](https://man7.org/linux/man-pages/man1/strace.1.html) — all the options used above (`-e trace=`, `-c`, `-f`).
- [The Linux Kernel documentation](https://docs.kernel.org/) — the official reference for how the kernel is organised and configured.

**Next:** [lesson 02 — Processes](02_processes.md).
