# DP-09 · Online judge

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [09 — queues](../01-fundamentals/09_message_queues_and_streaming.md), [11 — rate limiting](../01-fundamentals/11_rate_limiting.md), [14 — security](../01-fundamentals/14_security_fundamentals.md) and [cloud and container security](../../12-cybersecurity/04-systems-and-network-security/05_cloud_and_container_security.md) · Full design problem · Difficulty: medium · ~60 min · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design a website like LeetCode or Codeforces. People write a program in the browser and send it. Your servers run it with hidden tests and say: accepted, wrong answer, too slow, too much memory, or crashed.

- **3,000 problems**, 20 programming languages.
- **3 million runs per day**, either a real submission or a quick try with the examples. One run needs 2 seconds of processor time on average, compiling included, and has about 50 tests.
- Every Sunday evening there is a **contest** with 30,000 participants. In the first minutes nearly everybody sends the easy problem: 30,000 submissions in 5 minutes, in addition to the normal evening.

Targets:
- **Safety:** you run programs of strangers. No program may read the hidden tests or other people's code, reach the network, or disturb another program.
- **Fairness:** the same program gets the same result on a quiet morning and in the contest.
- **Speed:** a result within 5 seconds normally (95 %), within 15 seconds in the contest.
- **No submission is lost**, and none is counted twice.

Out of scope: the editor in the browser, discussions, payment. The ranking of a contest is [DP-06](DP-06_game_leaderboard.md).

**Deliver** (the minutes are a suggestion):
- requirements and estimates, above all the number of processor cores (10 min);
- API, data model and one diagram (15 min);
- deep dives: (a) running dangerous programs, (b) the queue and the contest, (c) fair time limits (25 min);
- failure modes and trade-offs (10 min).

## Rubric

**Basics**

- [ ] Puts a **queue** between the website and the machines that run programs.
- [ ] Calculates processor cores (60 on average, 380 in the contest), and not only requests per second.
- [ ] Never runs a program inside the web server.
- [ ] Has limits for time, memory and output.

**Solid**

- [ ] Compares a process, a container and a small virtual machine, and decides with a reason.
- [ ] Also limits what people forget: the number of processes, the size of files, the network, and the **compiler**.
- [ ] The hidden answers never enter the sandbox.
- [ ] A worker that dies doesn't lose the submission, and a submission that is judged twice counts once.
- [ ] Adds machines *before* the contest, because its time is known.

**Strong**

- [ ] Distinguishes processor time from waiting time, and uses both limits.
- [ ] Explains why two programs on neighbouring cores disturb each other, and what the judge does about it.
- [ ] Gives contest, normal submissions and quick tries different priorities without starving anyone.
- [ ] Says how 80,000 old submissions are judged again after a wrong test was found.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Write down five nasty programs that you would send to annoy this website. What does each of them need in order to do harm?
</details>

<details><summary>Hint 2 — the expensive number</summary>

190 requests per second are nothing for a web server. But how many of them can *one* machine with 16 cores judge per second, if each takes 2 seconds?
</details>

<details><summary>Hint 3 — fairness</summary>

The limit is 1 second. Your solution needs 0.9 seconds on an empty machine. Now twelve other programs run beside it. Which clock do you read, and is that enough?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average)

| Question | Calculation | Result |
|---|---|---|
| Runs, average and evening | 3 M ÷ 10⁵ s, × 3 | 30/s, 90/s |
| Start of a contest | 30,000 ÷ 300 s | 100/s on top: **190/s** |
| Busy cores, average | 30 × 2 s | 60 |
| Busy cores, contest | 190 × 2 s | **380** |
| Machines with 16 cores, 12 used for judging | 60, 180 and 380 ÷ 12 | 5 on average, 15 in the evening, **32 in the contest** |
| Programs to store | 3 M × 3 KB | 9 GB per day |
| All tests | 3,000 problems × 5 MB | 15 GB |

*What the numbers decide:* the website is small, and one database is enough. The cost lies in processors, and the need changes by a factor of 6 between an average hour and the contest. All tests fit on the disk of every machine, so a worker never waits for them.

**2. API**

| Call | Answer |
|---|---|
| `POST /submissions {problem, language, code, kind}` with `Idempotency-Key` | `202` and a `submission_id`; `kind` is `submit` or `try` |
| `GET /submissions/{id}` | status, later the result with time and memory |
| `GET /problems/{id}` | text and examples, from the CDN |

The browser asks every second until the result is there. With 190 runs per second and 5 seconds each, about 950 people are waiting, so 950 requests per second. That's fine, and simpler than a WebSocket.

**3. Data model**

- `submissions(id, user_id, problem_id, test_version, language, code_ref, kind, status, attempt, verdict, cpu_ms, memory_kb, created_at)`
- `problems(id, title, limits per language, current test_version)`
- tests: files in object storage, one folder per version, never changed

`test_version` belongs to each result. Without it, nobody can say later what "accepted" meant.

**4. High-level design**

```mermaid
flowchart TD
    U["Browser"] --> API["Web service"]
    API -->|"code"| OBJ[("Object storage<br/>code, tests")]
    API -->|"row + outbox"| DB[("Submissions")]
    DB --> Q["Queues<br/>contest · submit · try · again"]
    Q --> W["Worker<br/>12 places per machine"]
    OBJ -.->|"tests, kept on disk"| W
    W --> SB["Sandbox<br/>fresh for each run"]
    SB -->|"output only"| W
    W -->|"verdict"| DB
    DB -->|"accepted in a contest"| R["Ranking"]
```

*Reading the diagram:* the worker knows the tests, and the sandbox knows only the program and the input of one test. The output comes back, and the worker compares it *outside*.

**5. Deep dive: running dangerous programs**

Start with the attacks (hint 1):

| Program | Defence |
|---|---|
| endless loop | limit for processor time |
| `sleep(3600)` | limit for the time on the clock |
| needs 50 GB of memory | memory limit of the control group (*cgroup*) |
| starts processes until nothing works any more | limit for the number of processes |
| prints 100 GB | stop reading after 10 MB and end the program |
| fills the disk | read-only system, a small folder in memory |
| sends the tests to the internet, or digs for coins | no network at all |
| reads the expected answers | they aren't there |
| C++ code whose *compilation* takes an hour or includes `/dev/random` | the compiler runs in a sandbox with limits as well |
| leaves a process or a file for the next program | a fresh sandbox for each run, destroyed afterwards |
| uses an error in the operating system's kernel | a second wall, see below |

How thick must the wall be?

| | Start | Protects against an error in the kernel? | Use |
|---|---|---|---|
| process with limits | some ms | no | never alone |
| container or [isolate](https://github.com/ioi/isolate) (namespaces, cgroups, filter for system calls) | some 10 ms | no: all share one kernel | contests with known people |
| small virtual machine ([Firecracker](https://www.usenix.org/conference/nsdi20/presentation/agache)) | about 125 ms | yes: each has its own kernel | **strangers from the internet** |

*Decision:* a small virtual machine per run, and the limits of a container inside it. The start costs 0.125 s, and a few prepared machines per worker hide even that. But use **one sandbox per run, not one per test**: 50 starts of 0.3 s would be 15 seconds.

Behind the sandbox there's a last line of defence. The workers live in their own network, without any password for the database. They receive jobs and return results. If somebody does break out, they find a machine that is thrown away every night.

The heart of a worker is small. This program shows the limits and the verdicts. It is **not** a sandbox: these programs could still read your files.

```python
import resource
import subprocess
import sys


def judge(program: str, given: str, expected: str, cpu: int = 1, memory: int = 200 * 2**20) -> str:
    def limits() -> None:                         # runs in the new process, before the program starts
        resource.setrlimit(resource.RLIMIT_CPU, (cpu, cpu + 1))
        resource.setrlimit(resource.RLIMIT_AS, (memory, memory))

    try:
        run = subprocess.run([sys.executable, "-I", "-c", program], input=given, text=True,
                             capture_output=True, timeout=3 * cpu, preexec_fn=limits)
    except subprocess.TimeoutExpired:
        return "Time limit (waited too long)"
    if run.returncode < 0:
        return "Time limit (too much computing)"
    if run.returncode > 0:
        return "Runtime error: " + run.stderr.strip().splitlines()[-1]
    return "Accepted" if run.stdout.split() == expected.split() else "Wrong answer"


programs = {
    "right":         "print(sum(map(int, input().split())))",
    "wrong":         "print(max(map(int, input().split())))",
    "endless loop":  "while True: pass",
    "sleeping":      "import time; time.sleep(60)",
    "crash":         "print(int('five'))",
    "memory hog":    "x = 'a' * 10**9",
}
for name, program in programs.items():
    print(f"{name:<13} {judge(program, '2 3 5', '10')}")
```

```text
right         Accepted
wrong         Wrong answer
endless loop  Time limit (too much computing)
sleeping      Time limit (waited too long)
crash         Runtime error: ValueError: invalid literal for int() with base 10: 'five'
memory hog    Runtime error: MemoryError
```

The sleeping program is caught only by the second clock, because it uses nearly no processor time. And the memory hog looks like a normal crash: to say "memory limit" honestly, ask the control group if it stopped the program.

**6. Deep dive: the queue and the contest**

**Nothing lost, nothing double.** The web service writes the row and an outbox entry in one transaction. A worker takes a job for 60 seconds (a *lease*). If it dies, the job appears again, and `attempt` goes up by one. The result is written with a condition: `UPDATE … WHERE id = :id AND attempt = :attempt AND status = 'RUNNING'`. So a slow first worker can't overwrite the result of the second one.

**What if we don't add machines?** With 20 machines we judge 120 per second, and 190 arrive. After 5 minutes 21,000 are waiting, and the last one waits almost **3 minutes**. In a contest of 90 minutes that's unacceptable. Automatic scaling reacts too late, because new machines need minutes. But we know the calendar: start 35 machines ten minutes before, and stop them afterwards.

**Four queues:** contest, submit, try, and "judge again". A worker takes from the contest first, but 15 % of the places always belong to the others. Otherwise nobody outside the contest gets an answer for an hour. Within a queue the jobs are ordered by person: whoever already has one waiting gets the next one later. Without this rule, one person with a script fills the queue.

**Less work:** stop at the first failed test. In the contest run only 10 chosen tests at once and the other 40 after the end. That saves most of the processor time in the hot minutes. The price is that "accepted" becomes "accepted for now", so the page must say so.

**Judging again.** A test was wrong, and 80,000 submissions depend on it. That's 160,000 core seconds. With 60 free cores it takes 45 minutes in the lowest queue. It creates new results with the new `test_version`, and the old ones stay visible.

**7. Deep dive: a fair time limit**

- **Processor time, not the clock on the wall.** A program that waits because others are running doesn't pay for it. The limit on the wall is three times larger and only catches sleepers.
- **But neighbours still disturb.** Two programs on one core with two threads share its arithmetic units, and all cores share the cache and the memory bus. The same program can then need clearly more processor time. So each program gets one fixed core, the second thread of this core stays empty, and the four cores that don't judge do the rest of the work.
- **One type of machine.** A faster processor is another limit. Every morning each machine runs a known program, and a machine that differs by more than 5 % isn't used.
- **Generous limits.** Take the time of our own solution times 3, and for each language its own factor. Python needs more than C++, and Java a moment to start.
- **Near the limit, try again.** If a run ends between 90 % and 110 % of the limit, run it twice more and take the best time. Few runs are so close, so it costs little.

**What is "right"?** Compare words, not bytes, so that a space at the end doesn't matter. For decimal numbers allow a small difference. If several answers are right ("print any shortest way"), the problem brings its own **checker**: a program that looks at input and output and decides.

**8. Failure modes**

| What breaks | What people see | Reaction |
|---|---|---|
| a worker machine dies | the result comes a minute later | the lease ends, another worker takes the job |
| one program crashes every worker that takes it | the queue slows down | after 3 attempts set it aside, answer "internal error", tell a person |
| more participants than expected | longer waiting, the page shows the place in the queue | close the queue "try" first, then run fewer tests at once |
| a test is wrong | many right solutions are refused | new `test_version`, judge again, extend the contest |
| the database fails over | nothing can be sent for a minute | the browser keeps the code and repeats with the same key |

**9. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| small virtual machines | containers only | everybody is known, for example an exam at a school |
| machines by the calendar | always 32 machines | contests every day |
| tests on each worker's disk | load them for each run | tests grow to terabytes |
| the browser asks each second | server pushes the result | many more people waiting, or progress test by test |
</details>

## Follow-up questions

**1. A person can't see the hidden tests, but sends 200 programs that crash on purpose if the first number is larger than 1,000, 500, 250 … What is happening, and do you stop it?**

<details><summary>Answer</summary>

The verdict itself carries information. Each submission answers one yes-or-no question about a hidden test, so the test can be read bit by bit. I can't close this completely, because a judge must give verdicts. But I make it slow and useless: at most one submission waiting and some per minute for each person, a penalty in contests for each wrong try, and no details about hidden tests. After the contest all tests may be public anyway. And a solution that prints known answers from a table is found by adding a few new tests and judging again.
</details>

**2. A new customer wants to use your judge as a service: their AI agent writes programs and runs 1,000 of them per second. What changes?**

<details><summary>Answer</summary>

It is about ten times our evening load, so 2,000 cores all the time. That can't share the queues of the website. I give it its own pool of workers, its own quota, and a price per core second. Safety becomes more difficult, because these programs *need* things that I forbid today: packages, files, perhaps the network. So the network goes through a proxy with a list of allowed addresses, and each customer's sandboxes never share a machine with others. Fair timing isn't important here, so I can use both threads of each core and get more out of each machine.
</details>

**3. Two participants sent nearly the same program. How do you find such pairs among 100,000 submissions?**

<details><summary>Answer</summary>

Not during the contest, and not by comparing all pairs: that would be 5 billion. Afterwards a batch job removes comments and names, so that only the structure is left. It takes hashes of short overlapping pieces, keeps a selection of them as a *fingerprint*, and looks up which programs share many rare pieces ([rolling hashes](../../08-dsa/24_string_algorithms.ipynb)). Pieces that are in the template of the problem don't count. The result is a list for a person, never an automatic punishment: for an easy problem, equal solutions are normal.
</details>

## More practice

- [isolate](https://github.com/ioi/isolate) — the sandbox of the International Olympiad in Informatics; its manual lists every limit that you need.
- [Firecracker: Lightweight Virtualization for Serverless Applications (2020)](https://www.usenix.org/conference/nsdi20/presentation/agache) — why AWS Lambda doesn't trust containers alone.
- [12 — Distributed job scheduler](../02-case-studies/12_distributed_job_scheduler.md) — leases, attempts and priorities in full.
- [DP-06 — Game leaderboard](DP-06_game_leaderboard.md) — the ranking of the contest.
