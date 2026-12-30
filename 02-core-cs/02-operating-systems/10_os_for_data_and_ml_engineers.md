# OS for data and ML engineers — containers, monitoring, limits and GPUs

**02 · Core CS › Operating systems · Lesson 10** · ~110 min · Level: Core · Prerequisites: [lesson 02 — Processes](02_processes.md), [lesson 08 — Virtual memory](08_virtual_memory.md), [lesson 09 — Storage, file systems and I/O](09_storage_file_systems_and_io.md) · updated: 2026-11-20

## What you'll learn

- Explain what a **container** is (namespaces plus cgroups plus a file-system image) and how it differs from a **virtual machine**.
- Use **namespaces** and read **cgroup v2** files to see how limits on memory, CPU and process count are enforced.
- Write and run the **basic Docker commands**, and say what image layers and volumes are.
- Read **`top`, `htop`, `ps`, `free`, `vmstat`, `df` and `lsof`** to answer "what is slow?" and "what is full?".
- Explain **file descriptors** and **`ulimit`**, and fix a "Too many open files" error.
- Describe the **GPU software stack** (driver, CUDA runtime, container toolkit) and read the fields of `nvidia-smi`.

## Big picture

An apartment building has one set of pipes, wiring and a foundation (the **kernel**) shared by every flat. Each flat has its own door, its own keys and its own meter, and cannot see into the others (**isolation**), and the landlord can limit the water each flat uses (**resource limits**). A **virtual machine** is the alternative: a separate house for each tenant, with its own foundation and wiring, built on a plot managed by a very thin landlord. Safer walls, much more to build and keep running.

You, as a data or ML engineer, meet the OS in four practical places:

| Where | Typical question | Section |
|---|---|---|
| Deploying | "Why does it work on my laptop but not in the container?" | 1 to 4 |
| Debugging a slow or killed job | "Is it CPU, RAM, disk or the GPU? Why `Killed`?" | 5 |
| Running many things | "Too many open files", "Resource temporarily unavailable" | 6 |
| Training | "Why does `torch.cuda.is_available()` say False?" | 7 |

Where it builds on earlier lessons: namespaces and cgroups are processes ([lesson 02](02_processes.md)) with limits; memory limits trigger the OOM killer ([lesson 08](08_virtual_memory.md)); volumes and overlay file systems are file systems ([lesson 09](09_storage_file_systems_and_io.md)).

## 1. Virtual machines versus containers

A **virtual machine** (VM) emulates a whole computer. A **hypervisor** (KVM, Xen, Hyper-V, VMware, or the one in Apple's and Windows' tooling) runs on the hardware, and each VM runs **its own kernel** on virtual CPUs, memory and disks. A **container** is just an **ordinary process, or group of processes, on the host's kernel**, made to see a restricted view of the system.

```mermaid
flowchart TB
    subgraph vm["Virtual machines"]
        HW1["Hardware"] --> HV["Hypervisor"]
        HV --> G1["Guest kernel A + app A"]
        HV --> G2["Guest kernel B + app B"]
    end
    subgraph ct["Containers"]
        HW2["Hardware"] --> K["One host kernel"]
        K --> C1["Container A: app A + its files"]
        K --> C2["Container B: app B + its files"]
    end
```

| | **Virtual machine** | **Container** |
|---|---|---|
| Kernel | its own (any OS) | shared with the host: **same kernel, so Linux containers need a Linux kernel** |
| Start-up | tens of seconds | well under a second (it is starting a process) |
| Size | gigabytes (a full OS image) | megabytes to a few gigabytes (app and libraries only) |
| Overhead | memory for a second kernel, virtualised devices | almost none; native speed |
| Isolation | strong (separate kernels, hardware-enforced boundary) | weaker (a kernel bug can cross it) |
| Typical use | running different OSes, strong multi-tenant isolation | packaging and shipping applications, microservices, ML jobs |

On macOS and Windows, "Docker Desktop" runs a small **Linux VM** and puts your containers inside it, which is why file sharing with the host is slower and why a container can only run Linux programs there. Many cloud platforms combine both: containers inside VMs, or "micro-VMs" such as Firecracker that boot in a fraction of a second to get VM isolation at nearly container cost.

There is **no "container" system call**. A container is built from two kernel features, **namespaces** (what a process can *see*) and **cgroups** (what a process can *use*), plus a root file system image.

## 2. Namespaces: what a process can see

A **namespace** wraps a global resource so that processes inside see their own private copy. Linux has these (as of Linux 7.0):

| Namespace | Isolates | Effect inside |
|---|---|---|
| **pid** | process IDs | the first process is PID 1; it cannot see host processes |
| **mnt** | mount points | its own file-system tree |
| **net** | network devices, IPs, ports, routing | its own `eth0`, port 80 can be used by many containers |
| **uts** | host name | its own host name |
| **ipc** | shared memory, message queues | cannot see others' IPC objects |
| **user** | user and group IDs | "root" inside can be an ordinary user outside |
| **cgroup** | the cgroup tree view | sees its own cgroup as the root |
| **time** | clocks (boot and monotonic offsets) | its own offsets |

Every process belongs to one namespace of each kind, which you can see in `/proc/<pid>/ns` (the IDs hidden here):

```text
$ ls -l /proc/self/ns        # trimmed to name -> type
cgroup -> cgroup:[<id>]    ipc -> ipc:[<id>]    mnt -> mnt:[<id>]    net -> net:[<id>]
pid -> pid:[<id>]          time -> time:[<id>]  user -> user:[<id>]  uts -> uts:[<id>]
```

Two processes share a namespace exactly when those numbers are equal. You can create namespaces yourself, without root and without Docker, with `unshare`. Here, an ordinary user starts a shell in **new user and PID namespaces** (this does not start a container and changes no system setting; it requires that the kernel allows unprivileged user namespaces, which this Ubuntu machine does):

```text
$ unshare --user --map-root-user --pid --fork --mount-proc sh -c 'echo "inside: id=$(id -u) shell_pid=$$"; ps -eo pid,comm | head -5'
inside: id=0 shell_pid=1
    PID COMMAND
      1 sh
      3 ps
      4 head
```

**What just happened:** inside the new namespaces the shell believes it is **user 0 (root)** and **PID 1**, and `ps` sees only the three processes of this tiny world: the thousands of processes of the host are invisible. Outside, the same shell is an ordinary unprivileged process with a normal PID and the user's ordinary UID. That is isolation by *naming*: nothing is copied or emulated. Docker does the same for every container, with all the namespace types at once.

## 3. cgroups: what a process can use

**Control groups (cgroups)** organise processes into a tree and attach **limits and accounting** to each group: memory, CPU time, number of processes, disk I/O. **cgroup v2** (one unified tree, mounted at `/sys/fs/cgroup`) is the default on current distributions (as of November 2026: all major ones, and Docker and Kubernetes support it); the older v1 had a separate tree per resource. This machine uses v2:

```text
$ stat -fc %T /sys/fs/cgroup
cgroup2fs
$ cat /sys/fs/cgroup/cgroup.controllers
cpuset cpu io memory hugetlb pids rdma misc dmem
$ cat /proc/self/cgroup
0::/user.slice/user-<uid>.slice/user@<uid>.service/app.slice/<application>.scope
```

Each group is a directory; its files are the knobs. For the group of the program that ran these commands:

```text
memory.current: 4106059776      # bytes used now (about 3.8 GiB)
memory.max:     max             # no limit
memory.high:    max             # no throttling threshold
pids.max:       37401           # most processes and threads allowed
pids.current:   342
memory.events:  low 0 high 0 max 0     (plus oom and oom_kill counters)
```

**What just happened:** these are plain text files. `memory.current` is the accounting; `max` means unlimited. A container runtime creates a cgroup per container and writes the requested limits into these files. Writing `1073741824` into `memory.max` would cap the group at 1 GiB. Above `memory.high` the group is **throttled** (forced into reclaim, slow); at `memory.max` with nothing reclaimable, the kernel runs the **OOM killer inside that cgroup only** and increments `oom_kill` in `memory.events`. That is exactly what a `Killed` message in a container or `OOMKilled` in Kubernetes is.

The main controllers and what happens when a limit is hit:

| Controller | Setting | At the limit |
|---|---|---|
| **memory** | `memory.max` (hard), `memory.high` (soft) | slow reclaim, then **OOM kill** |
| **cpu** | `cpu.max` = `<quota> <period>` (e.g. `200000 100000` = 2 CPUs); `cpu.weight` for sharing | **throttled**: the group is paused until the next period (shows as latency spikes) |
| **pids** | `pids.max` | `fork` fails with "Resource temporarily unavailable" |
| **io** | `io.max`, `io.weight` | I/O is throttled |

A classic trap for ML code: inside a container limited to 2 CPUs on a 64-core host, `os.cpu_count()` and many libraries still report **64**, so a library starts 64 threads, all squeezed into 2 CPUs worth of quota and heavily throttled. Set the thread counts explicitly (`OMP_NUM_THREADS`, `torch.set_num_threads`, DataLoader `num_workers`) or use `len(os.sched_getaffinity(0))` or the cgroup file. Similarly, memory tools (`free`) inside a container may show the **host's** memory, while the real limit sits in `memory.max`.

## 4. Docker basics

**Docker** packages an application and its file system into an **image**, and runs images as containers. Vocabulary:

| Term | Meaning |
|---|---|
| **Image** | a read-only template: a stack of file-system **layers** plus metadata (default command, environment) |
| **Layer** | a set of file changes; layers are shared between images and cached, so rebuilding after a small change is fast |
| **Container** | a running (or stopped) instance of an image: its processes, namespaces, cgroup and a thin writable layer on top |
| **Registry** | a store of images (Docker Hub, GitHub Container Registry, a cloud provider's) |
| **Volume / bind mount** | storage outside the container's writable layer, to keep data or share it with the host |
| **Dockerfile** | the recipe that builds an image, one layer per instruction |

Layers are stacked with an **overlay file system** (`overlayfs`): the container sees the union of all read-only layers with its writable layer on top (copy-on-write at file level, the same idea as [lesson 07](07_memory_management.md)). Anything the container writes into its own layer **disappears when the container is removed**, which is why data goes in volumes.

A small Dockerfile for a Python job (a block of text, not run here):

```dockerfile
FROM python:3.12-slim          # base image, from a registry
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt   # this layer is cached until requirements.txt changes
COPY . .                       # copy the code last: it changes most often
CMD ["python", "train.py"]
```

Commands you will use daily:

```bash
docker build -t myjob:1.0 .                     # build an image from the Dockerfile
docker run --rm -it myjob:1.0                   # run, remove the container on exit, interactive
docker run -d --name web -p 8080:80 nginx       # detached; host port 8080 -> container port 80
docker run --memory 2g --cpus 2 myjob:1.0       # set memory.max and cpu.max for this container
docker run -v "$PWD/data:/data" myjob:1.0       # bind mount a host folder (data survives the container)
docker ps                                       # running containers (docker ps -a: all)
docker logs -f web                              # follow a container's output
docker exec -it web sh                          # open a shell inside a running container
docker stats                                    # live CPU, memory, I/O per container
docker images                                   # local images
docker stop web && docker rm web                # stop, then remove
```

On the machine used to verify this lesson, the Docker command line is installed (`Docker version 29.9.1`) but the daemon was not running, so no container was started and no real container output is shown. For a feel of the output, **illustrative** (not from this machine):

```text
$ docker stats --no-stream
CONTAINER ID   NAME   CPU %   MEM USAGE / LIMIT   MEM %   PIDS
<id>           web    0.05%   9.1MiB / 2GiB       0.44%   3
```

**What just happened (illustrative):** `MEM USAGE / LIMIT` reads `memory.current` and `memory.max` of the container's cgroup; `PIDS` reads `pids.current`. If `MEM %` approaches 100 the OOM killer is near.

Docker hygiene that matters for data work: pin image versions (not `latest`); put heavy, rarely-changing steps early in the Dockerfile for cache reuse; do not bake data or secrets into images; use `.dockerignore`; run as a non-root user where possible; use volumes for datasets and checkpoints.

## 5. Monitoring: what is slow, what is full?

When a job is slow or dies, ask in this order: **CPU? memory? disk? network? GPU?** The OS answers each with a standard tool.

| Tool | Answers | Read this |
|---|---|---|
| `top` / `htop` | what is using CPU and memory now | `%CPU`, `RES`, state `S`/`R`/`D`, load average |
| `ps` | snapshot of processes | `ps -eo pid,rss,vsz,stat,comm --sort=-rss` |
| `free -h` | RAM and swap | the `available` column |
| `vmstat 1` | memory, swap, I/O, CPU per second | `si`/`so` (swap), `wa` (I/O wait), `r` (run queue) |
| `iostat -x 1` | per-disk utilisation and latency | `%util`, `await` (needs the `sysstat` package) |
| `df -h`, `df -i`, `du -sh` | disk space and inodes | `Use%`, `IUse%` |
| `lsof` | open files, sockets, who holds a deleted file | `lsof -p <pid>`, `lsof +L1`, `lsof -i :8080` |
| `ss -tulpn` | listening and connected sockets | who owns a port |
| `nvidia-smi` | GPU use and memory | section 7 |

### `top`

```text
$ top -b -n1 | head -8        # Linux 7.0.0, 12 CPUs
top - <time> up 11:29,  1 user,  load average: 0.02, 0.12, 0.21
Tasks: 392 total,   1 running, 391 sleeping,   0 stopped,   0 zombie
%Cpu(s):  0.0 us,  1.5 sy,  0.0 ni, 96.9 id,  0.8 wa,  0.0 hi,  0.8 si,  0.0 st
MiB Mem :  31264.2 total,   9340.2 free,  11270.1 used,  12323.5 buff/cache
MiB Swap:   8192.0 total,   8192.0 free,      0.0 used.  19994.1 avail Mem
```

**What just happened:** the **load average** (0.02, 0.12, 0.21 over 1, 5 and 15 minutes) is the average number of tasks that were running or waiting to run (and, on Linux, tasks stuck in uninterruptible disk wait); compare it with the **number of CPUs (12)**: a load of 12 would mean all cores busy, a sustained load of 30 would mean a queue. The CPU line splits time into `us` (user code), `sy` (kernel), `ni` (low priority), `id` (idle), `wa` (**waiting for I/O**), `hi`/`si` (interrupts), `st` (stolen by the hypervisor: a VM neighbour is using your CPU). Here: 96.9% idle. In the `Mem` line, `buff/cache` is the page cache ([lesson 09](09_storage_file_systems_and_io.md)) and `avail Mem` is what programs could still get: 19,994 MiB.

**Process states** in `STAT`/`S`: `R` running or runnable, `S` sleeping (interruptible), **`D` uninterruptible sleep** (waiting for disk or a network file system; cannot be killed, and many `D` tasks mean an I/O problem), `Z` zombie ([lesson 02](02_processes.md)), `T` stopped. A snapshot of this machine: 291 `S`, 101 `I` (idle kernel threads), 1 `R`.

### Memory: VSZ, RSS and `free`

```text
$ ps -eo pid,rss,vsz,stat,comm --sort=-rss | head -3
    PID   RSS        VSZ STAT COMMAND
  <pid> 1042476 1523645996 Sl  <browser>
  <pid>  978452    1106492 Ssl <antivirus daemon>
```

**What just happened:** `VSZ` (virtual size, in KiB) for the browser is about **1.4 TiB**, `RSS` (resident set size, the pages actually in RAM) about 1 GiB. Virtual size counts address space that was reserved or mapped but never touched ([lesson 08](08_virtual_memory.md)), so it is nearly useless for "how much memory does it use". Use **RSS**, and when many processes share pages (forked workers, shared libraries) the **PSS** (proportional set size, in `/proc/<pid>/smaps_rollup`), which divides shared pages among their users. For the whole machine read `free -h`: `available`, not `free` (lesson 09). Output of `vmstat 1 2` on this machine:

```text
procs -----------memory---------- ---swap-- -----io---- -system-- -------cpu-------
 r  b   swpd   free   buff  cache   si   so    bi    bo   in   cs us sy id wa st gu
 1  0      0 10296484 591680 11381332    0    0   147   314 3563    5  2  1 97  0  0  0
 0  0      0 10297020 591724 11381384    0    0     0  7596 2427 4078  1  1 98  0  0  0
```

The first line is the average since boot, the second the last second. `r` is runnable tasks (compare with CPUs), `b` tasks blocked on I/O, `si`/`so` KiB per second swapped in and out (**both zero is healthy**), `bi`/`bo` blocks read and written, `cs` context switches per second, `wa` percentage of CPU time waiting for I/O.

### A diagnosis recipe

| Symptom | Likely cause | Check |
|---|---|---|
| high `us`, load above CPU count | CPU bound; too many threads | `top`, `ps`, `nproc` |
| high `wa`, tasks in `D` | slow disk or network storage | `iostat -x`, `vmstat` (`bi`, `bo`) |
| `si`/`so` non-zero, `available` small | memory pressure, swapping | `free`, `/proc/pressure/memory`, biggest `RSS` |
| `Killed` / exit code 137 | OOM kill (cgroup or system) | `dmesg`, `memory.events`, `docker inspect` |
| "No space left on device" | blocks or inodes full | `df -h`, `df -i`, `lsof +L1` |
| high `st` | noisy neighbour on a cloud VM | resize or move the instance |

(Exit code 137 = 128 + 9: the process was killed by signal 9, SIGKILL; the OOM killer sends that.)

## 6. File descriptors and `ulimit`

A **file descriptor** (FD) is a small integer that a process uses to refer to an open file, **socket, pipe or device** ([lesson 01](01_what_an_os_does.md)). Every process starts with three: 0 (stdin), 1 (stdout), 2 (stderr). Each `open`, `socket` or `pipe` returns the next free number. A look at a process's own table:

```text
$ ls -l /proc/self/fd | awk '{print $9,$10,$11}'     # trimmed; run from a shell
0 -> /dev/null
1 -> pipe:[<id>]
2 -> <a log file>
3 -> /proc/<pid>/fd
```

(The `3` is the directory handle `ls` itself opened to read this list.) `lsof` shows the same, system-wide or per process. A sample for a shell (`lsof -p <pid>`, home path hidden):

```text
FD   TYPE NAME
cwd  DIR  /tmp
rtd  DIR  /
txt  REG  /usr/bin/bash
mem  REG  /usr/lib/x86_64-linux-gnu/libc.so.6
```

Here `cwd` is the current directory, `txt` the program file, `mem` a memory-mapped file ([lesson 09](09_storage_file_systems_and_io.md)).

Resources are limited: each process has a **soft limit** (the one enforced) and a **hard limit** (the ceiling it may raise the soft one to), shown by `ulimit` or `/proc/<pid>/limits`:

```text
$ ulimit -Sn; ulimit -Hn          # soft and hard limit on open files
524288
524288
$ grep -E "open files|processes|stack" /proc/self/limits
Max stack size        8388608    unlimited    bytes
Max processes         124670     124670       processes
Max open files        524288     524288       files
$ cat /proc/sys/fs/file-nr        # allocated, unused, system-wide max
15767   0   9223372036854775807
```

**What just happened:** this machine has a generous limit of 524,288 open files per process (a systemd default on current distributions); many older systems and many container runtimes default to **1,024** (soft). The stack limit is 8 MiB (soft), the number of processes 124,670. The last line shows the system-wide count of open file handles, 15,767 now.

**Running into the limit**, for real (limit lowered to 40 for the experiment, Python 3.14.4):

```text
37 opened, then: [Errno 24] Too many open files: '/dev/null'
```

**What just happened:** the process already had 3 descriptors open (and a few more used by the interpreter), so only 37 more opens fitted before `EMFILE`, error 24: "Too many open files". Servers hit this when they leak sockets (forgetting `close`) or simply hold more than 1,024 connections, and data loaders hit it when each of many workers opens many files, or when shared-memory tensors are passed between processes (PyTorch's `file_descriptor` sharing strategy uses one descriptor per shared tensor).

How to handle it:

| Fix | How |
|---|---|
| Close what you open | `with open(...)`; `socket.close()`; connection pools with limits |
| Raise the soft limit in a shell | `ulimit -n 65535` (up to the hard limit) |
| Raise it for a service | systemd: `LimitNOFILE=65535` in the unit; Docker: `--ulimit nofile=65535:65535` |
| Raise the hard limit (system-wide) | `/etc/security/limits.conf` or systemd defaults (needs root) |
| Find the leak | `lsof -p <pid> \| wc -l` repeatedly; `ls /proc/<pid>/fd \| wc -l` |

Other `ulimit` values worth knowing: `-u` (max user processes; `fork` fails with "Resource temporarily unavailable" at the limit), `-s` (stack size, which deep recursion can exhaust, [lesson 02](02_processes.md)), `-v` (virtual memory), `-c` (core dump size: 0 disables dumps). In Python: `resource.getrlimit(resource.RLIMIT_NOFILE)`; the experiment above used `resource.setrlimit`.

## 7. GPU and driver basics

A **GPU** is a separate processor with its own memory (VRAM), reached over the PCIe bus. The OS does not schedule GPU code the way it schedules CPU threads. Instead a **vendor driver** in the kernel and a user-space library do the work. For NVIDIA the stack, bottom to top, is:

```mermaid
flowchart TD
    A["Your code: PyTorch, TensorFlow, JAX"] --> B["CUDA runtime and libraries: cudart, cuBLAS, cuDNN"]
    B --> C["CUDA driver API: libcuda.so, installed with the driver"]
    C --> D["Kernel driver: nvidia.ko, device files /dev/nvidia0, /dev/nvidiactl"]
    D --> E["The GPU hardware: SMs, VRAM"]
```

| Component | Where it lives | Version rule |
|---|---|---|
| **Driver** (kernel module + `libcuda.so`) | on the **host**; needs root to install | must be **new enough** for the CUDA version the program was built with |
| **CUDA toolkit / runtime** (`cudart`, cuBLAS, cuDNN…) | with the program: inside the pip wheel, conda environment or container image | chooses the CUDA version your code uses |
| **Framework** (PyTorch…) | in the environment, built against one CUDA version | |

The key fact for containers: the **driver is on the host and is shared**, the CUDA libraries are **inside the image**. A GPU container needs the **NVIDIA Container Toolkit**, which injects the host's driver libraries and the `/dev/nvidia*` device files into the container (`docker run --gpus all …`). The driver supports older CUDA runtimes (backward compatible), not the other way round, so "my new image needs a newer driver on the host" is a common failure.

**What is in `nvidia-smi`.** The tool talks to the driver and prints one block per GPU. This machine has **no NVIDIA GPU and no driver** (`nvidia-smi: command not found`, no `/dev/nvidia*`), so what follows is **illustrative output, not from this machine**:

```text
+-----------------------------------------------------------------------------+
| NVIDIA-SMI 5xx.xx       Driver Version: 5xx.xx       CUDA Version: 13.x     |
|-------------------------------+----------------------+----------------------+
| GPU  Name        Persistence-M| Bus-Id        Disp.A | Volatile Uncorr. ECC |
| Fan  Temp  Perf  Pwr:Usage/Cap|         Memory-Usage | GPU-Util  Compute M. |
|===============================+======================+======================|
|   0  <GPU model>         On  | 00000000:01:00.0 Off |                    0 |
| N/A   54C    P0   190W / 300W |  31200MiB / 40960MiB |     96%      Default |
+-------------------------------+----------------------+----------------------+
| Processes:                                                                  |
|  GPU   PID   Type   Process name                                GPU Memory  |
|    0   <pid>   C    python                                        31190MiB  |
+-----------------------------------------------------------------------------+
```

| Field | Meaning | What to look for |
|---|---|---|
| **Driver Version** | version of the installed driver | must meet your CUDA runtime's minimum |
| **CUDA Version** | the highest CUDA version this **driver** supports (not what is installed) | commonly misread as the toolkit version |
| **Memory-Usage** | VRAM used / total | near the limit: next allocation raises "CUDA out of memory" |
| **GPU-Util** | % of the last sample period during which a kernel was running | low (<50%) while training: the GPU is starved (slow data loading, CPU bottleneck) |
| **Pwr / Temp / Perf (P0-P12)** | power draw, temperature, performance state | thermal or power throttling lowers speed |
| **Processes** | which processes hold GPU memory (in containers the PID may not match yours) | finding leftover jobs holding VRAM |

Useful practice: `nvidia-smi -l 1` (refresh every second) or `nvidia-smi dmon`; `CUDA_VISIBLE_DEVICES=0,1` (limit which GPUs a process sees; `""` hides all); in PyTorch `torch.cuda.is_available()`, `torch.cuda.mem_get_info()`. On this CPU-only machine the course's PyTorch build reports (real output):

```text
2.15.0+cpu False None
```

That is the PyTorch version (`+cpu`: the CPU-only wheel), `cuda.is_available()` is `False`, and the CUDA version it was built with is `None`. A common cause of `False` on a machine that *does* have a GPU is exactly such a CPU-only build, or a driver too old for the build's CUDA version, or a container started without `--gpus`. Two GPU memory facts: **VRAM is not virtual memory**: there is no paging to disk by default, so exceeding it is an immediate out-of-memory error, and GPU memory is **not** shown in `free`. (Other vendors differ: AMD uses ROCm and `rocm-smi`, Apple GPUs share the main memory.)

## Visualize it

Everything in this lesson on one picture: a container is a process with three attachments.

```mermaid
flowchart LR
    P["Process: python train.py"] --> NS["Namespaces: pid, mnt, net, uts, ipc, user. Defines what it can see."]
    P --> CG["cgroup: memory.max, cpu.max, pids.max. Defines what it can use."]
    P --> FS["Root file system: image layers plus a writable layer. Defines what it runs."]
    P -.->|"device files and driver libraries injected"| GPU["GPU driver on the host"]
    NS --> K["Shared host kernel"]
    CG --> K
    FS --> K
```

**Reading the diagram:** there is one kernel for all containers; the three boxes on the left are three independent mechanisms and each can be used alone (`unshare` for namespaces, writing to a cgroup file for limits, `chroot` for the file system). Docker is the convenient package of all three. When something goes wrong, ask which of the three: "it cannot *see* the file" (mount namespace or volume), "it was *killed* or throttled" (cgroup), "the library is *missing*" (image).

## Common mistakes

- **"A container is a lightweight VM."** It has no kernel of its own. A kernel exploit or a kernel setting (such as `vm.overcommit_memory`) affects all containers on the host.
- **Trusting `os.cpu_count()` or `free` inside a container.** They report the host. Read the cgroup limits, and set thread and worker counts explicitly.
- **Storing data in the container's writable layer.** It vanishes with the container. Use volumes or bind mounts for datasets, checkpoints and logs.
- **Using the `latest` tag in production.** The image changes under you and builds stop being reproducible. Pin versions (or digests).
- **Copying the whole project before installing dependencies.** Any code change invalidates the cache and reinstalls everything. Copy `requirements.txt` first, install, then copy the code.
- **Reading `VSZ` as memory use, or `free` instead of `available`.** Use RSS or PSS, and `available`.
- **Ignoring state `D` and `wa`.** A "slow CPU" is often a slow disk: look at `vmstat` and `iostat` before optimising code.
- **Leaking file descriptors and then raising the limit.** A higher limit only delays the crash. Close what you open and find the leak with `lsof`.
- **Confusing the "CUDA Version" in `nvidia-smi` with the installed toolkit.** It is the maximum the driver supports.
- **Giving a container more GPU or CPU than the code can use, or no limits at all.** One runaway job then starves its neighbours or triggers a node-wide OOM. Set `--memory`, `--cpus` and GPU selection deliberately.

## Interview corner

**Q1. What is the difference between a container and a virtual machine?**

<details><summary>Answer</summary>

A VM virtualises hardware: a hypervisor runs several guest operating systems, each with its own kernel. A container virtualises the operating system: it is an ordinary process (group) on the host's kernel, given an isolated view by namespaces and limited by cgroups, with its own root file system from an image. Containers start in milliseconds, are small and have near-native performance, but share the host kernel and therefore offer weaker isolation and can only run programs for the host's OS kernel. VMs are heavier but give stronger isolation and can run any OS.
</details>

**Q2. What are namespaces and cgroups, and what does each provide?**

<details><summary>Answer</summary>

Namespaces limit what a process can **see**: its own view of process IDs, mounts, network interfaces, host name, IPC objects and user IDs. cgroups limit what a process can **use** and account for it: memory, CPU time, number of processes, I/O. A container is a process with a set of namespaces, a cgroup and a separate root file system. Neither mechanism alone is a container.
</details>

**Q3. A containerised training job exits with code 137 and the message "Killed". What happened and how do you investigate?**

<details><summary>Answer</summary>

137 = 128 + 9, so the process received SIGKILL, typically from the OOM killer because the container's cgroup reached `memory.max`. Check `docker inspect` (`OOMKilled: true`), the `oom_kill` counter in the cgroup's `memory.events`, and `dmesg` on the host. Remedies: raise the limit, reduce the memory use (smaller batch size, fewer DataLoader workers, streaming or memory-mapped data instead of loading everything), or fix a leak. Note that the page cache counts toward the limit but is reclaimable, so look at RSS and anonymous memory rather than total.
</details>

**Q4. How would you find out why a Linux server is slow?**

<details><summary>Answer</summary>

Go through the resources in order. CPU: `top` or `vmstat` (`us`, `sy`, run queue `r` against the number of CPUs; load average). Memory: `free` (`available`), `vmstat` swap columns `si`/`so`, pressure in `/proc/pressure/memory`. Disk: `vmstat` `wa`, `iostat -x` (`%util`, `await`), processes in state `D`. Network: `ss`, `sar`. Then find the process responsible (`top`, `ps --sort`, `lsof`) and decide whether to fix the application or the capacity. In a cloud VM also look at `st` (steal time).
</details>

**Q5. What is a file descriptor? What does "Too many open files" mean and how do you fix it?**

<details><summary>Answer</summary>

A file descriptor is a per-process small integer referring to an open file, socket, pipe or device; 0, 1 and 2 are stdin, stdout and stderr. Each process has a soft and a hard limit (`ulimit -n`; `RLIMIT_NOFILE`), and exceeding the soft limit makes `open` or `socket` fail with `EMFILE`, "Too many open files". Fixes: close descriptors properly (use context managers), find leaks with `lsof -p` or `/proc/<pid>/fd`, and raise the limit for the shell (`ulimit -n`), the service (`LimitNOFILE`) or the container (`--ulimit nofile`) if the workload really needs more.
</details>

**Q6. What is the difference between VSZ and RSS? Which one tells you if a process is using too much memory?**

<details><summary>Answer</summary>

VSZ is the size of the virtual address space the process has mapped, including memory never touched, files mapped but not read, and shared libraries. RSS is the part currently resident in RAM. RSS is the better indicator of real use, but it double counts pages shared between processes; PSS (proportional set size) divides shared pages among their users and is the fair number when many workers share memory.
</details>

**Q7. A PyTorch program says `torch.cuda.is_available()` is False on a machine with a GPU. What do you check?**

<details><summary>Answer</summary>

(1) Is the NVIDIA driver installed and loaded: does `nvidia-smi` work, do `/dev/nvidia*` files exist? (2) Is PyTorch a CUDA build (`torch.version.cuda` not `None`), not the `+cpu` wheel? (3) Is the driver new enough for the CUDA version that PyTorch was built with (the "CUDA Version" in `nvidia-smi` must be at least that)? (4) In a container, was it started with the NVIDIA Container Toolkit (`--gpus all`)? (5) Is `CUDA_VISIBLE_DEVICES` hiding the devices?
</details>

## Exercises

### Exercise 1 — read the cgroup (easy)

A container's cgroup shows `memory.max` = `2147483648` and `memory.current` = `2000000000`. How much headroom is left in MiB, and what happens when the program allocates more than that and the kernel cannot reclaim anything?

<details><summary>Solution</summary>

2,147,483,648 − 2,000,000,000 = 147,483,648 bytes ÷ 1,048,576 ≈ **140.6 MiB** (the limit is exactly 2 GiB). Past the limit the kernel first reclaims (drops page cache, swaps if allowed); if it cannot, it runs the **OOM killer inside that cgroup**, which kills a process with SIGKILL (exit code 137) and increments `oom_kill` in `memory.events`. Other containers on the host are not affected.
</details>

### Exercise 2 — interpret `vmstat` (easy)

`vmstat 1` shows `r` = 14, `b` = 0, `si` = 0, `so` = 0, `us` = 97, `wa` = 0 on an 8-CPU machine. Where is the bottleneck?

<details><summary>Solution</summary>

**CPU.** 97% user time with no I/O wait and no swapping, and a run queue (`r`) of 14 against only 8 CPUs: six tasks are always waiting for a CPU. Fix by reducing parallelism (fewer threads than CPUs), optimising the code, or adding CPUs.
</details>

### Exercise 3 — which tool? (medium)

Match each question to a command: (a) which process listens on port 8080; (b) which deleted file is still holding disk space; (c) how many inodes are left; (d) is the machine swapping right now.

<details><summary>Solution</summary>

(a) `ss -tulpn | grep 8080` or `lsof -i :8080`. (b) `lsof +L1` (open files with link count below 1, i.e. deleted). (c) `df -i`. (d) `vmstat 1` (look at `si`/`so`) or `free` and `/proc/pressure/memory`.
</details>

### Exercise 4 — fix the Dockerfile (medium)

```dockerfile
FROM python:latest
COPY . /app
RUN pip install -r /app/requirements.txt
CMD ["python", "/app/train.py"]
```

Give three improvements and say why each helps.

<details><summary>Solution</summary>

1. **Pin the base image** (`python:3.12-slim`): `latest` changes over time and breaks reproducibility; `slim` is smaller. 2. **Copy `requirements.txt` first, install, then copy the code**: the dependency layer stays cached while only the code changes. 3. **Add `.dockerignore`** (`.git`, datasets, notebooks, virtual environments) so the build context and the image stay small and no secrets or data are baked in; keep data in a volume. Also acceptable: `--no-cache-dir` for pip, run as a non-root `USER`.
</details>

### Exercise 5 — the thread explosion (hard)

A data-processing job runs fine on a laptop with 8 cores but is 5 times slower in a Kubernetes pod limited to 2 CPUs on a 64-core node; `top` inside the pod shows 64 busy threads and `cpu.stat` shows a large `nr_throttled`. Explain, and fix it.

<details><summary>Solution</summary>

The libraries (NumPy/BLAS, OpenMP, a thread pool) ask the OS for the CPU count and see **64** (the host's), so they start 64 threads. The cgroup allows only 2 CPUs of run time per period (`cpu.max`), so as soon as the threads have used the quota, the **whole group is paused until the next period**: `nr_throttled` counts those pauses and latency suffers, on top of the thread-switching overhead. Fix: set the number of threads to the quota (`OMP_NUM_THREADS=2`, `MKL_NUM_THREADS`, `torch.set_num_threads(2)`, a worker pool of 2), or read the limit from the cgroup (`cpu.max`) at start-up; consider requesting whole CPUs and avoiding limits that are lower than the thread count.
</details>

### Exercise 6 — design: GPU job in a container (hard)

You must run a training job in a container on a GPU server shared by three teams. List what you configure, in terms of this lesson, so the job starts, finds the GPU, and cannot harm the others.

<details><summary>Solution</summary>

- **GPU access:** NVIDIA driver on the host, NVIDIA Container Toolkit, `docker run --gpus '"device=1"'` (or `CUDA_VISIBLE_DEVICES`) to give the job only its own GPU; an image whose CUDA runtime is supported by the host driver (check `nvidia-smi` "CUDA Version").
- **Limits (cgroups):** `--memory` and `--memory-swap` so a leak triggers an OOM kill of this container only; `--cpus` plus matching thread and DataLoader worker counts; `--pids-limit`; for shared memory used by DataLoader workers, a large enough `--shm-size`.
- **Files:** datasets as read-only bind mounts or volumes, checkpoints on a volume (not the writable layer), `--ulimit nofile` raised if the loaders open many files.
- **Hygiene:** pinned image tag, non-root user, no secrets in the image (pass them at run time), log to stdout (`docker logs`).
- **Observe:** `docker stats`, `nvidia-smi dmon`, and `vmstat` / PSI on the host to confirm nothing is starving.
</details>

## Recap

- A **container** is a normal process on the shared host kernel, isolated by **namespaces** (what it sees), limited by **cgroups** (what it uses) and given its own **root file system image**; a **VM** has its own kernel and stronger isolation at higher cost.
- **cgroup v2** exposes limits as plain files (`memory.max`, `cpu.max`, `pids.max`); hitting the memory limit means an **OOM kill** (exit 137), hitting the CPU limit means **throttling**.
- In containers, `cpu_count()` and `free` may show the **host**: set thread and worker counts explicitly.
- **Docker:** images are layered and read-only; containers add a writable layer that is lost on removal, so use **volumes**; order Dockerfile steps for cache reuse.
- **Monitoring:** look at CPU, memory (`available`, `si`/`so`), disk (`wa`, `D` state, `df -h` and `-i`) and open files (`lsof`); prefer **RSS/PSS** to VSZ.
- **File descriptors** are limited per process (`ulimit -n`); "Too many open files" means leak or too low a limit.
- The **GPU driver lives on the host**, the CUDA runtime in the image; `nvidia-smi` shows driver, supported CUDA version, VRAM and utilisation.

## Go deeper

- [Docker docs — Get started](https://docs.docker.com/get-started/) — images, containers, volumes and the daily commands, from the source.
- [Linux kernel docs — Control Group v2](https://docs.kernel.org/admin-guide/cgroup-v2.html) — every cgroup v2 controller and file, including memory, CPU and PIDs.
- [Linux man page — namespaces(7)](https://man7.org/linux/man-pages/man7/namespaces.7.html) — the namespace types and the system calls (`clone`, `unshare`, `setns`).
- [Linux man page — getrlimit(2)](https://man7.org/linux/man-pages/man2/getrlimit.2.html) — resource limits such as open files and processes, soft versus hard.
- [NVIDIA Container Toolkit documentation](https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/latest/index.html) — how GPUs are exposed to containers.
- [Brendan Gregg — Linux Performance](https://www.brendangregg.com/linuxperf.html) — the standard map of tools for each resource, including the "60 second" checklist.

**Next:** [03-networking · lesson 01 — Networking fundamentals](../03-networking/01_networking_fundamentals.md).
