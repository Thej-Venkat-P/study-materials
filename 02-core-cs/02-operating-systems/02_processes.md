# Processes — a program in motion, and how Unix creates them

**02 · Core CS › Operating systems · Lesson 02** · ~90 min · Level: Core · Prerequisites: [lesson 01 — What an OS does](01_what_an_os_does.md) · updated: 2026-11-20

## What you'll learn

- Explain the difference between a **program** and a **process**, and what the OS stores about each process (the **process control block**).
- Draw the **address-space layout** of a process (code, data, heap, stack) and read it from `/proc`.
- Name the **process states** and the events that move a process between them.
- Use `fork`, `exec` and `wait` from Python and predict what each prints.
- Explain a **context switch**, what it saves, and why it is not free.
- Recognise **zombie** and **orphan** processes and say who cleans them up.
- Compare the main **inter-process communication (IPC)** mechanisms: pipes, signals, shared memory, sockets.

## Big picture

A **program** is a file on disk: instructions and data, sitting still, like a recipe in a cookbook. A **process** is that recipe being cooked: a kitchen with a cook, the ingredients on the counter, a place in the recipe where the cook has got to, and a few pans on the stove. You can cook the same recipe in ten kitchens at once: one program, ten processes, each with its own state.

The OS gives every process the **illusion of its own private machine**: its own CPU (time-sliced), its own memory addresses (starting from zero), its own open files. [Lesson 01](01_what_an_os_does.md) showed the protection boundary; this lesson shows what the kernel keeps for each process to make the illusion work.

| Idea | Where it shows up later |
|---|---|
| process = running program with its own address space | [lesson 03](03_threads_and_concurrency_basics.md): threads share one address space instead |
| states and context switches | [lesson 04](04_cpu_scheduling.md): the scheduler picks which *ready* process runs |
| fork/exec/wait | every shell, `subprocess`, Docker ([lesson 10](10_os_for_data_and_ml_engineers.md)), Python `multiprocessing` |
| address space and virtual memory | lessons 07–08 |

All demos run on **Linux, kernel 7.0.0, Python 3.14.4**; process ids are hidden (`<number>`) and timings vary on your machine.

## 1. What the OS knows about a process

For every process the kernel keeps a record called the **process control block (PCB)**. In Linux it is a C structure called `task_struct`. Typical contents:

| Field | Meaning |
|---|---|
| **PID**, parent PID | the process's number and who created it |
| **State** | running, ready, sleeping, stopped, zombie (section 3) |
| **Saved registers and program counter** | where to resume when the process gets the CPU again |
| **Memory map** | the page tables describing its address space ([lesson 07](07_memory_management.md)) |
| **Open file table** | descriptors 0, 1, 2, 3, … and what they point to |
| **Scheduling info** | priority, how much CPU it has used ([lesson 04](04_cpu_scheduling.md)) |
| **Credentials** | the user id that owns it, which decides permissions |
| **Accounting** | CPU time, context-switch counts, memory use |

Linux shows much of this through the virtual `/proc` file system. This script prints a few fields about *itself*:

```python
for line in open("/proc/self/status"):
    ...  # print Name, State, Pid, PPid, Threads, VmSize, VmRSS, context switches
```

```text
Name                      python3
State                     R (running)
Pid                       <number>
PPid                      <number>
Uid                       <uid>
Threads                   1
VmSize                    18880 kB
VmRSS                     12116 kB
voluntary_ctxt_switches   0
nonvoluntary_ctxt_switches 1
```

**What just happened:** `/proc/self` always means "the process reading it". The process sees `State: R (running)` because it is running at the very moment it reads. `VmSize` is the size of its **virtual** address space (18 MB), `VmRSS` the part currently in physical RAM (12 MB): [lesson 08](08_virtual_memory.md) explains why they differ. The two last lines count how often the kernel took the CPU away (next sections). `PPid` is the **parent**: every process except PID 1 was created by another process, so processes form a **tree** (`pstree` draws it).

## 2. The address space

Each process sees a contiguous range of addresses that belong to it alone. The standard layout, from low addresses to high:

```mermaid
flowchart TB
    S["Stack: function calls, local variables, grows downward"]
    G["Unused gap"]
    M["Memory-mapped regions: shared libraries, mmap files"]
    H["Heap: malloc and new, grows upward"]
    D["Data: global and static variables"]
    T["Text: the program's machine code, read-only"]
    S --> G
    G --> M
    M --> H
    H --> D
    D --> T
```

*(The picture lists the regions from the highest address at the top down to the lowest at the bottom.)*

| Region | Contains | Notes |
|---|---|---|
| **Text (code)** | machine instructions | read-only and executable; shareable between processes running the same program |
| **Data** | globals, statics (initialised and zero-filled) | fixed size |
| **Heap** | memory you ask for at run time (`malloc`, Python objects) | grows upward, managed by the allocator |
| **Memory maps** | shared libraries, files mapped with `mmap` | libraries are loaded once into RAM and shared |
| **Stack** | one **stack frame** per active function call: arguments, locals, return address | grows downward; a very deep recursion exhausts it (a stack overflow) |

The kernel gives you the real map in `/proc/self/maps`. This script adds up the regions of a running Python interpreter by type (file names replaced by categories):

```bash
$ python3 maps.py      # prints permission, total size and kind of each group of regions
rw-p    5244 KiB  [anonymous]
r-xp    3608 KiB  file: python program
r--p    3076 KiB  file: python program
r-xp    2660 KiB  file: shared library
rw-p    1944 KiB  [heap]
r--p    1172 KiB  file: shared library
rw-p     620 KiB  file: python program
r--p     336 KiB  file: other file
rw-p     136 KiB  [stack]
```

**What just happened:** the first column is the **permissions**: `r` read, `w` write, `x` execute, `p` private (copy-on-write, see section 5). Executable code (`r-xp`) is never writable, writable data (`rw-p`) is never executable: that rule blocks a whole class of attacks. The Python interpreter's code (3.6 MB) and the C library (2.7 MB) are file-backed. `[heap]` is about 1.9 MB, `[stack]` only 136 KB (it grows on demand), and the largest group is **anonymous** memory (5 MB), not backed by a file: that is where Python's own allocator keeps its objects. The numbers will differ for your Python build, the categories will not.

## 3. Process states

A process is not always running. At any instant it is in one of a few **states**:

```mermaid
stateDiagram-v2
    [*] --> New
    New --> Ready: admitted
    Ready --> Running: scheduler dispatch
    Running --> Ready: preempted by timer interrupt
    Running --> Waiting: blocks on I/O or an event
    Waiting --> Ready: I/O or event completes
    Running --> Terminated: exit
    Terminated --> [*]: parent collects exit status
```

| State | Meaning | Linux letter in `ps` |
|---|---|---|
| **Ready** (runnable) | could run, waiting for a CPU | `R` |
| **Running** | executing on a CPU right now | `R` |
| **Waiting** (blocked, sleeping) | cannot run until something happens: a disk read, a timer, a lock, input | `S` (interruptible), `D` (uninterruptible disk wait) |
| **Stopped** | paused by a signal (for example `Ctrl+Z`) | `T` |
| **Zombie** | finished, but the parent has not yet collected the result | `Z` |

Notice the **three arrows out of Running**: it can be *preempted* (back to Ready, because its time slice ended), it can *block* (to Waiting, because it asked for something slow) or it can *exit*. Only the scheduler ([lesson 04](04_cpu_scheduling.md)) moves Ready to Running. A process on a CPU doing nothing but waiting would waste it, so blocking hands the CPU to another process at once.

You can count the two kinds of "leaving the CPU" from `/proc`. The script below stays busy for half a second, then sleeps 50 times for 10 ms:

```text
busy loop : {'voluntary_ctxt_switches': 0, 'nonvoluntary_ctxt_switches': 25}
sleep loop: {'voluntary_ctxt_switches': 50, 'nonvoluntary_ctxt_switches': 0}
```

**What just happened:** the busy loop never asked to wait, so it was **preempted** by the timer 25 times (*involuntary* switches). The sleeping loop gave up the CPU by itself each time it called `sleep`: exactly 50 *voluntary* switches, 0 involuntary. A process with mostly voluntary switches is I/O-bound; one with mostly involuntary switches is CPU-bound. Schedulers use that distinction (lesson 04). The involuntary number varies from run to run; the 50 does not.

## 4. Creating processes: `fork`, `exec`, `wait`

On Unix, a process is created in two steps, both system calls:

- **`fork()`** makes a copy of the calling process. After it returns there are **two** processes, running the same code at the same point. It returns **0 in the child** and the **child's PID in the parent**, which is how the code tells them apart.
- **`exec()`** replaces the current process's code and data with a new program. The PID stays; the program changes. It does not return on success.
- **`wait()`** makes the parent sleep until a child exits and returns the child's **exit status**.

The shell's way to run `ls`: `fork` a child; in the child `exec("ls")`; in the parent `wait`. Splitting creation into *fork* and *exec* lets the child change things in between (redirect its stdout, close files) before the new program starts: that is exactly how `ls > out.txt` works.

```mermaid
sequenceDiagram
    participant P as Parent shell
    participant C as Child process
    P->>C: fork creates a copy
    Note over C: same code, own memory, fork returned 0
    C->>C: optional setup, for example redirect stdout
    C->>C: exec ls replaces its program
    Note over C: runs ls, then exits with a status
    P->>P: wait sleeps until the child ends
    C-->>P: exit status delivered
```

### `fork` in Python

Python exposes the system calls in the `os` module (Linux and macOS only):

```python
import os

x = 10
pid = os.fork()                      # one process becomes two, here
if pid == 0:                         # fork returns 0 in the child
    x += 1
    print("child : fork returned 0; x =", x, flush=True)
    os._exit(7)                      # exit code 7
else:                                # fork returns the child's pid in the parent
    _, status = os.waitpid(pid, 0)   # wait for the child, collect its status
    print("parent: fork returned a pid > 0:", pid > 0, "; x =", x)
    print("parent: child's exit code =", os.waitstatus_to_exitcode(status))
```

```text
child : fork returned 0; x = 11
parent: fork returned a pid > 0: True ; x = 10
parent: child's exit code = 7
```

**What just happened:** one `fork()` call, two returns. The child incremented *its* copy of `x` to 11; the parent's `x` is still 10: after `fork` the processes have **separate memory**. `waitpid` blocked until the child exited and returned its status; `waitstatus_to_exitcode` decoded it to 7, the number the child passed to `_exit`. (`os._exit` ends the process at once without running Python's cleanup, which is the right thing in a forked child.)

### `exec` in Python

```python
import os

pid = os.fork()
if pid == 0:
    os.execvp("echo", ["echo", "I am now the echo program"])   # replaces this process image
    print("never printed: exec does not return on success")
else:
    os.waitpid(pid, 0)
    print("parent: child finished")
```

```text
I am now the echo program
parent: child finished
```

**What just happened:** the child process, a copy of Python, called `execvp`: its code, data, heap and stack were thrown away and replaced by the `echo` program, which printed its text and exited. The `print("never printed ...")` line did not run because there was no Python left to run it: a successful `exec` never returns. The parent waited, then printed its line. This is the entire recipe for "run another program".

### A surprising detail: buffered output is copied too

The child inherits a *copy* of the parent's memory, which includes **unflushed output buffers**. When the output goes to a file or a pipe (not a terminal), Python buffers it:

```python
import os, sys
sys.stdout.write("printed before fork, still in the buffer; ")
pid = os.fork()
sys.stdout.write(f"{'child' if pid == 0 else 'parent'} line\n")
if pid: os.wait()
```

Run with its output sent to a pipe (`python3 buf.py | cat`):

```text
printed before fork, still in the buffer; child line
printed before fork, still in the buffer; parent line
```

**What just happened:** the first sentence was written *once* but appears *twice*. It was still in the buffer when `fork` copied the process, and both processes flushed their copy at exit. Flush before forking (`flush=True` or `sys.stdout.flush()`) to avoid the duplicate. On a terminal, output is line-buffered and you would not see this, which is why the bug surprises people only when they redirect.

## 5. Copy-on-write: why `fork` is cheap

Copying a process's whole memory on every `fork` would be slow, and most children call `exec` immediately, throwing the copy away. So the kernel does not copy: parent and child share the **same physical pages**, marked read-only. Only when one of them *writes* to a page does the kernel copy that single page for the writer (**copy-on-write**, [lesson 07](07_memory_management.md)). That is the meaning of the `p` (private) flag in section 2. The cost of one `fork` is therefore mostly copying the page tables, not the data. On this machine one `fork` + exit + `wait` in Python measured about 0.6 ms.

## 6. Context switches

When the kernel stops one process and starts another on the same CPU, it performs a **context switch**:

1. Save the running process's **registers** and program counter into its PCB.
2. Choose the next process (the scheduler, [lesson 04](04_cpu_scheduling.md)).
3. Load the next process's saved registers; switch to its **address space** (page tables, [lesson 07](07_memory_management.md)).
4. Return to user mode, which resumes the process exactly where it stopped.

A context switch is **pure overhead**: no user code runs while it happens. Beyond the direct cost (saving and restoring state, around a microsecond), there is an indirect cost: the CPU caches and the TLB (lesson 07) hold the *old* process's data, so the new process starts slow until they refill. A rough measurement: two processes passing one byte back and forth through two pipes, which forces two switches per round trip:

```text
round trip through two pipes: 4.5 us (two context switches + 4 syscalls)     # typical on this machine, 12 cores
round trip through two pipes: 2.3 us    # same program pinned to one CPU (taskset -c 0)
```

**What just happened:** each round trip includes two context switches and four system calls and costs a few microseconds, so a single switch is on the order of **1–3 µs** here; the numbers move between runs and between machines. Pinning to one CPU made it *faster* because both processes then share one CPU's caches and the wake-up does not need to interrupt another core. The practical lesson: a program that switches millions of times a second (too many threads, too small time slices) spends real time in the kernel doing nothing useful.

## 7. Zombies and orphans

**Zombie.** A process that has *finished* but whose parent has not yet called `wait`. The kernel must keep a small PCB entry so the parent can still read the exit status. It uses almost no memory, but it holds a PID. We can create one on purpose and look at it with `ps`:

```python
import os, subprocess, time

def state(pid):
    out = subprocess.run(["ps", "-o", "stat=,comm=", "-p", str(pid)], capture_output=True, text=True).stdout
    return out.split() or "(no such process)"

pid = os.fork()
if pid == 0:
    os._exit(0)                      # the child exits at once
time.sleep(0.2)
print("child exited, parent has not waited:", state(pid))
os.waitpid(pid, 0)
print("after waitpid:                      ", state(pid))
```

```text
child exited, parent has not waited: ['Z', 'python3']
after waitpid:                        (no such process)
```

**What just happened:** the child had exited, but `ps` still lists it, with state **`Z`** (zombie). It is not running and cannot be killed (it is already dead); only the parent's `wait` removes it, and right after `waitpid` the process is gone. A long-running parent that forgets to `wait` slowly fills the PID table with zombies. Remedies: always `wait`, or handle `SIGCHLD`, or have the parent exit (then PID 1 cleans up).

**Orphan.** A process whose **parent exited first**. The kernel gives it a new parent: PID 1 (or the nearest "subreaper" process), which calls `wait` on adopted children. The next script starts a process, which starts a child and exits at once; the grandchild reports who its parent is afterwards:

```python
import os, time

r, w = os.pipe()
middle = os.fork()
if middle == 0:                      # the "middle" process
    me = os.getpid()
    if os.fork() == 0:               # the grandchild will be orphaned
        os.close(r)
        time.sleep(0.3)              # by now the middle process has exited
        new_parent = os.getppid()
        name = open(f"/proc/{new_parent}/comm").read().strip()
        os.write(w, f"old parent is still my parent: {new_parent == me}; adopted by: {name}".encode())
        os._exit(0)
    os._exit(0)                      # the middle process exits at once
os.close(w)
os.waitpid(middle, 0)
print("grandchild says ->", os.read(r, 200).decode())
```

```text
grandchild says -> old parent is still my parent: False; adopted by: systemd
```

**What just happened:** the grandchild's parent died while it slept; when it asked for its parent again it got a different one, `systemd` (PID 1 on this machine; on some systems a per-user `systemd` instance does the adopting). Orphans are harmless: that is how background daemons are started (a **daemon** deliberately orphans itself). Note the pipe: the grandchild used it to send its answer to the original process: our first IPC.

## 8. Inter-process communication (IPC)

Since processes have separate memory, they need explicit mechanisms to talk. A pipe in Python:

```python
import os

r, w = os.pipe()
pid = os.fork()
if pid == 0:
    os.close(w)
    print("child read:", os.read(r, 100).decode(), flush=True)
    os._exit(0)
os.close(r)
os.write(w, b"hello through a pipe")
os.close(w)
os.waitpid(pid, 0)
```

```text
child read: hello through a pipe
```

**What just happened:** `os.pipe()` returns two descriptors, a read end and a write end, backed by a kernel buffer. After `fork` both processes hold both ends; each closes the end it does not use. Bytes written by the parent come out of the child's read end. This is what the shell's `|` creates between `sort` and `uniq` ([lesson 01](01_what_an_os_does.md)).

| Mechanism | What it is | Good for | Watch out |
|---|---|---|---|
| **Pipe** (anonymous) | one-way byte stream, between related processes | shell pipelines, parent-child | no message boundaries; related processes only |
| **Named pipe (FIFO)** | a pipe with a name in the file system | unrelated processes on one machine | still one-way |
| **Signal** | a tiny notification (`SIGINT`, `SIGTERM`, `SIGUSR1`) | "stop", "reload config", "child exited" | carries no data, handled asynchronously |
| **Shared memory** | the same physical pages mapped into two address spaces | big data, highest speed | you must synchronise access yourself ([lesson 05](05_synchronization.md)) |
| **Message queue** | kernel-managed queue of discrete messages | structured messages | size limits |
| **Socket** | two-way channel, local (Unix domain) or across a network | client/server, any two programs | more setup; the basis of networking |
| **File** | write, then read | simple, persistent | slow, needs coordination |

A signal from Python, delivered to our own process:

```python
import os, signal, time
got = []
signal.signal(signal.SIGUSR1, lambda s, f: got.append(signal.Signals(s).name))
os.kill(os.getpid(), signal.SIGUSR1)
time.sleep(0.01)
print("signal handled:", got)
```

```text
signal handled: ['SIGUSR1']
```

**What just happened:** we registered a **handler** for the user-defined signal `SIGUSR1`, sent that signal to ourselves with `os.kill` (the name is historical: it sends *any* signal), and the kernel ran the handler. The signal named only an event, not data. `SIGTERM` politely asks a process to exit (it can clean up); `SIGKILL` cannot be caught or ignored.

## Visualize it

A process's life, from the parent's point of view. The numbers 1–5 are the order of events when a shell runs a command:

```mermaid
flowchart TD
    A["1. Shell calls fork"] --> B{"Which process am I?"}
    B -->|"child, fork returned 0"| C["2. Child sets up redirections and closes files"]
    C --> D["3. Child calls exec: program replaced"]
    D --> E["4. New program runs, then exits"]
    E --> Z["Zombie until the parent waits"]
    B -->|"parent, fork returned the child pid"| F["2. Parent calls wait and sleeps"]
    F --> G["5. Wakes up with the exit status, zombie removed"]
    Z --> G
```

**Reading the diagram:** the same line of code, `fork()`, sends execution down both branches because the two processes get different return values. The only link between the branches is the *exit status*, passed from the dead child to the waiting parent. If the parent never waits, the left branch stays stuck at "Zombie"; if the parent dies first, the child is adopted by PID 1.

## Common mistakes

- **Treating a process and a program as the same thing.** One program can run as many processes, each with its own memory and state. Opening the same app twice makes two processes.
- **Expecting `fork` to share variables.** After `fork`, parent and child have separate copies: changing `x` in the child does not change it in the parent (section 4). Use IPC or shared memory.
- **Forgetting that `fork` returns twice.** Code after `fork()` runs in both processes. Always branch on the return value, and make the child end with `_exit` or `exec`, not by falling through into the parent's code.
- **Not flushing output before `fork`.** Buffered text is copied and printed twice when output is redirected (section 4). Flush first.
- **Never calling `wait`.** Dead children stay as zombies and use up PIDs. Call `wait`/`waitpid`, or use `subprocess.run`, which does it for you.
- **Trying to `kill` a zombie.** It is already dead; only its parent can remove it (or its parent's exit, which hands it to PID 1).
- **Assuming `cd` or `export` in a child affects the parent.** A child cannot change its parent's current directory or environment; that is why `cd` is a shell builtin ([lesson 01](01_what_an_os_does.md)) and why a script's `export` does not stay in your terminal.
- **Using `fork` after starting threads.** Only the forking thread exists in the child, and any lock held by another thread stays locked forever there. Python 3.12+ warns about this, and since Python 3.14 the default `multiprocessing` start method on Linux is `forkserver` rather than `fork`; request `fork` explicitly only if you understand the risk ([lesson 03](03_threads_and_concurrency_basics.md)).
- **Confusing the process states.** *Waiting* is not "slow": it is "cannot run until an event happens". A process stuck in `D` (uninterruptible sleep, usually a dying disk or network file system) cannot even be killed with `SIGKILL` until the I/O returns.

## Interview corner

**Q1. What is the difference between a program and a process?**

<details><summary>Answer</summary>

A program is a passive file: code and data on disk. A process is an *instance of a program in execution*: the code plus the current state (program counter, registers, stack, heap, open files) and the resources the OS has allocated to it. One program can have many processes at once; each has its own address space and PCB.
</details>

**Q2. What is a process control block and what does it contain?**

<details><summary>Answer</summary>

The kernel's per-process record (`task_struct` in Linux). It holds the PID and parent PID, the process state, saved registers and program counter, scheduling information (priority, CPU time used), memory-management information (page tables), the open-file table, credentials and accounting data. It is what the kernel saves into and restores from during a context switch.
</details>

**Q3. Describe the process states and the transitions between them.**

<details><summary>Answer</summary>

New → Ready (admitted); Ready → Running (dispatched by the scheduler); Running → Ready (preempted, for example its time slice ended); Running → Waiting (it requested I/O or waits for an event); Waiting → Ready (the event happened); Running → Terminated (it exited). A terminated process stays as a zombie until its parent reads the exit status. Only the scheduler moves processes from Ready to Running.
</details>

**Q4. What do `fork()` and `exec()` do, and why are they separate?**

<details><summary>Answer</summary>

`fork` creates a near-identical copy of the calling process (returns 0 in the child, the child's PID in the parent). `exec` replaces the calling process's program with a new one, keeping the PID and open file descriptors. They are separate so the child can adjust its environment between the two: redirect stdin/stdout, close descriptors, set resource limits, change directory: and only then load the new program. That is how shells implement `>` and `|`. Because most children `exec` immediately, `fork` uses copy-on-write so it copies almost nothing.
</details>

**Q5. What is a zombie process? How is it different from an orphan?**

<details><summary>Answer</summary>

A zombie has terminated but its parent has not yet called `wait`, so its PCB entry (exit status, PID) remains; it uses no CPU and little memory but ties up a PID, and it cannot be killed because it is already dead. An orphan is a *running* process whose parent has exited; the kernel re-parents it to `init`/`systemd`, which later waits for it. Zombies are fixed by making the parent wait (or by ending the parent); orphans are normal and harmless.
</details>

**Q6. What happens in a context switch, and why is it expensive?**

<details><summary>Answer</summary>

The kernel saves the running process's registers and program counter in its PCB, picks another process, loads that process's saved state and switches to its address space. Direct cost: the save/restore and the scheduler's work. Indirect cost: caches and the TLB are full of the old process's data, so the new one runs slowly until they warm up; a switch between processes (not threads) also changes page tables. No useful user work happens during it, so too-frequent switching lowers throughput.
</details>

**Q7. Name some IPC mechanisms and when you would use each.**

<details><summary>Answer</summary>

Pipes for simple one-way streams between a parent and child or in shell pipelines; signals for events without data (terminate, reload); shared memory for the fastest exchange of large data (needs synchronisation); sockets for two-way communication, locally or over a network, between unrelated programs; message queues for discrete messages. The trade-off is speed versus safety and convenience: shared memory is fastest but puts synchronisation on you; pipes and sockets copy data through the kernel but are simple and safe.
</details>

## Exercises

### Exercise 1 — count the processes (easy)

```python
import os
os.fork()
os.fork()
print("hello")
```

How many times is `hello` printed, and why? What if there were three `fork()` calls?

<details><summary>Solution</summary>

**4** times. The first `fork` makes 2 processes; both then run the second `fork`, which doubles again: 4 processes, each printing once. With *n* forks there are 2ⁿ processes, so three forks print 8 lines. (Output order is not defined, because the processes run independently.)
</details>

### Exercise 2 — predict the output (easy)

```python
import os
n = 5
pid = os.fork()
if pid == 0:
    n = n * 2
    print("child", n, flush=True)
    os._exit(0)
os.wait()
print("parent", n)
```

What does it print, in which order, and why does the parent not print 10?

<details><summary>Solution</summary>

`child 10`, then `parent 5`. The `wait` makes the parent print after the child has finished. The child changed its own copy of `n`; processes have separate address spaces after `fork` (copy-on-write copies the page when the child writes), so the parent's `n` is still 5.
</details>

### Exercise 3 — which state? (medium)

Say which state each process is in (Ready, Running, Waiting, Zombie): (a) a text editor waiting for a key press; (b) a video encoder on a 4-core machine that is one of 9 CPU-bound processes and is currently not on a CPU; (c) a process that called `exit` whose parent is busy and has not called `wait`; (d) a program in the middle of `read()` from a slow network disk.

<details><summary>Solution</summary>

(a) **Waiting** (blocked on input; the keyboard interrupt will make it Ready). (b) **Ready**: it could run but the 4 CPUs are in use by other processes. (c) **Zombie**. (d) **Waiting** (often `D` in `ps` for disk-like waits).
</details>

### Exercise 4 — write a mini-shell step (medium)

Write the Python code that runs `ls -l` in a **child** process, waits for it, and prints `exit code: N` where N is the child's exit code. Use `os.fork`, `os.execvp` and `os.waitpid`. What should the child do if `execvp` fails?

<details><summary>Solution</summary>

```python
import os

pid = os.fork()
if pid == 0:
    try:
        os.execvp("ls", ["ls", "-l"])
    except OSError:
        os._exit(127)          # exec failed (for example, command not found): the shell convention is 127
else:
    _, status = os.waitpid(pid, 0)
    print("exit code:", os.waitstatus_to_exitcode(status))
```

If `execvp` returns (raises), the child is still a copy of the parent and must **not** continue into the parent's code; it exits with a failure code. In real life `subprocess.run(["ls", "-l"])` does all of this for you, including the `wait`.
</details>

### Exercise 5 — design: a server that never leaks zombies (hard)

A simple server forks one child per incoming connection and keeps accepting new connections. After a week, `ps` shows thousands of `Z` processes and eventually `fork` fails with "Resource temporarily unavailable". Explain the bug and give two different ways to fix it.

<details><summary>Solution</summary>

- **Bug:** the parent never calls `wait` for its children, so every finished child stays a zombie; the number of processes (PIDs) per user is limited, so eventually `fork` fails.
- **Fix 1:** install a `SIGCHLD` handler that calls `waitpid(-1, WNOHANG)` in a loop to reap every finished child without blocking the accept loop.
- **Fix 2:** ignore children's exit status by setting the disposition of `SIGCHLD` to `SIG_IGN` (on Linux the kernel then reaps them automatically), *or* use the **double-fork** trick (the child forks a grandchild and exits at once; the grandchild is orphaned and adopted by PID 1, which reaps it).
- **Better design:** a fixed pool of worker processes or threads (or an event loop) so that no process is created per connection: this also avoids the cost of `fork` and unbounded process counts.
</details>

## Recap

- A **process** is a program in execution with its own address space; the kernel tracks it in a **PCB**. Processes form a tree, rooted at PID 1.
- The address space has **text** (code), **data**, **heap**, memory maps and **stack**; code is read-only and executable, data is writable and not executable.
- States: **ready**, **running**, **waiting**, **terminated**/**zombie**. Only the scheduler moves ready to running; blocking and preemption move a process off the CPU.
- Unix creates processes with **`fork`** (copy, using copy-on-write) then **`exec`** (replace the program); the parent **`wait`s** for the exit status.
- A **context switch** saves and restores registers and the address space and costs microseconds plus cache warm-up.
- **Zombies** are finished children not yet waited for; **orphans** are running children whose parent died and who are adopted by PID 1.
- Processes do not share memory by default; use **pipes, signals, sockets, shared memory** to communicate.

## Go deeper

- [OSTEP — The Abstraction: The Process](https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-intro.pdf) — process states, the process list and the API, in plain language.
- [OSTEP — Interlude: Process API](https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-api.pdf) — `fork`, `wait` and `exec` with C examples and the reasons for the design.
- [Python docs — the os module, process management](https://docs.python.org/3/library/os.html#process-management) — the `fork`, `exec*`, `wait*` functions used here, with platform notes.
- [Linux man page — fork(2)](https://man7.org/linux/man-pages/man2/fork.2.html) — exactly what is and is not copied, and the copy-on-write note.
- [Linux man page — proc(5)](https://man7.org/linux/man-pages/man5/proc.5.html) — the meaning of every field in `/proc/<pid>/status` and `/proc/<pid>/maps`.
- [Python docs — multiprocessing start methods](https://docs.python.org/3/library/multiprocessing.html#contexts-and-start-methods) — `fork`, `spawn` and `forkserver`, and the change of default in Python 3.14.

**Next:** [lesson 03 — Threads and concurrency basics](03_threads_and_concurrency_basics.md).
