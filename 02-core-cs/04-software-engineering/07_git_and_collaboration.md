# Git and collaboration — the commit graph, everyday commands, branching strategies and code review

**02 · Core CS › Software engineering · Lesson 07** · ~90 min · Level: Core · Prerequisites: [lesson 01 — SDLC models](01_sdlc_models.md), the command line basics from [lesson 01 of the operating-systems track](../02-operating-systems/01_what_an_os_does.md) · updated: 2026-11-20

## What you'll learn

- Explain what **git** stores: **commits** as snapshots linked into a **directed acyclic graph (DAG)**, and **branches** as movable labels on that graph.
- Use the everyday commands (`init`, `status`, `add`, `commit`, `log`, `diff`, `switch`, `merge`, `rebase`, `stash`, `restore`, `revert`) and read what they print.
- Describe the **three areas** (working tree, index or staging area, repository) and move changes between them.
- Compare **merge** and **rebase**, and state the golden rule for rewriting history.
- Choose between **Git Flow**, **GitHub flow** and **trunk-based development**, and explain how each connects to continuous delivery.
- Resolve a **merge conflict** by reading the markers, and run a good **pull request and code review**.
- Apply git practice to data and ML work: what to ignore, why not to commit big data or secrets, and how to keep experiments reproducible.

## Big picture

**Version control** records every change to a set of files, who made it and why, so you can go back, compare, and work in parallel without overwriting each other. **Git** is the dominant version control system (created by Linus Torvalds in 2005 for the Linux kernel). It is **distributed**: every developer's copy contains the full history, so most operations are local and fast, and there is no single point of failure. Hosting services such as GitHub, GitLab and Bitbucket add a shared remote copy, pull requests and permissions on top.

An analogy: a **shared notebook with an unlimited undo**, where every page you ever wrote is kept, each page says what changed since the previous one, and several people can write on their own copies of the notebook and then combine them.

| Without version control | With git |
|---|---|
| `report_final_v2_REAL.py` | One file; the history is in the repository |
| "Who broke this, and when?" | `git log`, `git blame`, `git bisect` |
| Two people edit the same file and one overwrites the other | Branches, merges, and conflicts shown explicitly |
| "It worked on my machine last week" | A commit identifies the exact code that ran |
| Fear of experiments | A branch is cheap; throw it away if it fails |

Later lessons depend on this one: tests run on every commit ([lesson 08](08_testing_and_quality.md)), the CI pipeline starts from a commit ([lesson 09](09_ci_cd_and_devops.md)), and data science work needs it for reproducibility ([lesson 06](06_data_science_project_lifecycle.md)).

## 1. What git stores: commits and the DAG

A **commit** is a snapshot of the whole project at one moment, plus a message, an author, a timestamp and a pointer to its **parent commit(s)**. Each commit has an ID, a **hash** (a 40-character fingerprint of its content, usually shortened to 7 characters). Because the hash covers the parent's hash too, history cannot be silently altered: change anything and every later hash changes.

Following parent pointers gives a graph that points back in time and never loops: a **directed acyclic graph**. A **branch** is only a **name pointing at one commit**; making a commit on a branch moves the name forward. `HEAD` is the pointer to "where you are now" (usually the current branch).

```mermaid
gitGraph
    commit id: "Start project"
    commit id: "Add training script"
    branch feature/metrics
    checkout feature/metrics
    commit id: "Add AUC metric"
    commit id: "Add F1 metric"
    checkout main
    commit id: "Document how to run"
    merge feature/metrics id: "Merge feature/metrics"
```

*Reading the diagram:* time runs left to right. Two commits were made on `main`, then a branch started from the second one. While the feature branch grew by two commits, `main` also moved (one documentation commit). The **merge commit** has *two parents*, one from each line, and joins them again. This is exactly the history the next section creates, so you can compare it with real git output.

### The three areas

Files live in three places, and most commands move changes between them.

```mermaid
flowchart LR
    WT["Working tree: files you edit"] -->|"git add"| IDX["Index (staging area): the next commit"]
    IDX -->|"git commit"| REPO["Repository: history of commits"]
    REPO -->|"git switch or restore"| WT
    REPO -->|"git push"| REM["Remote: shared copy"]
    REM -->|"git fetch, git pull"| REPO
```

*Reading the diagram:* editing changes only the working tree. `git add` chooses what goes into the next commit (the **index**, also called the staging area), and `git commit` records it. This two-step design lets you commit *part* of your edits as a tidy, focused commit.

## 2. Everyday commands, with real output

Every command below was run in a throw-away repository while writing this lesson, with a neutral identity (`Learner`). Commit hashes in your own repository will be different, and the real `git` prints extra hint lines that are omitted here. Output lines are shown as the tool printed them.

### Start, stage and commit

```bash
git init                      # create an empty repository in this folder
git add README.md prep.py     # move changes into the index
git commit -m "Start project"
git add train.py && git commit -m "Add training script"
git log --oneline --graph
```

```
* e1a236b Add training script
* dd1abec Start project
```

**What just happened:** two commits, newest first. `--oneline` shows the short hash and the message; `--graph` draws the line. Write commit messages as a short imperative sentence describing *what the change does* ("Add training script"), with a body when the *why* is not obvious.

`git status -s` is the command you will run most often: it lists changed files with two-letter codes (`??` new and untracked, `M` modified, `A` added, `AA` both added, which appears during a conflict).

### Branch, commit, merge

```bash
git switch -c feature/metrics            # create a branch and move onto it
# ... edit, add, commit twice: "Add AUC metric", "Add F1 metric"
git switch main
# ... meanwhile main gets a commit: "Document how to run"
git log --oneline --graph --all          # --all shows every branch
```

```
* 8098718 Add F1 metric
* 755ad79 Add AUC metric
| * b50396f Document how to run
|/  
* e1a236b Add training script
* dd1abec Start project
```

**What just happened:** the history has **diverged**. The two-commit feature line (left) and the one-commit `main` line (right) both start from `e1a236b`. Git cannot just move a label forward any more, so merging has to *create* a commit.

```bash
git merge feature/metrics
git log --oneline --graph
```

```
Merge made by the ort strategy.
 metrics.py | 2 ++
 1 file changed, 2 insertions(+)
 create mode 100644 metrics.py
*   acde001 Merge branch 'feature/metrics'
|\  
| * 8098718 Add F1 metric
| * 755ad79 Add AUC metric
* | b50396f Document how to run
|/  
* e1a236b Add training script
* dd1abec Start project
```

**What just happened:** git combined the two lines automatically, because they touched different files (`ort` is the name of git's current default merge algorithm). The result is the merge commit `acde001` with two parents. If `main` had *not* moved, git would have done a **fast-forward**: simply sliding the `main` label up to the feature's last commit, with no merge commit.

### Rebase: the same job, a different history

**Rebase** takes your commits and **replays them on top of another commit**, as though you had started your work from there. It produces a straight line.

```bash
git switch -c feature/plots              # new branch, one commit: "Add plots"
git switch main                          # main gains "Tune training" meanwhile
git switch feature/plots
git rebase main
git log --oneline --graph --all
```

```
Rebasing (1/1)Successfully rebased and updated refs/heads/feature/plots.
* 78f7b60 Add plots
* 64c3d93 Tune training
*   acde001 Merge branch 'feature/metrics'
...
```

**What just happened:** `Add plots` was originally made on top of the merge commit. After the rebase it sits on top of `Tune training` and has a **new hash** (`78f7b60`), because a commit's hash depends on its parent. Rebase *copied* the commit; the old one is orphaned. The history is now a straight line, with no merge commit.

### Merge or rebase?

| | **Merge** | **Rebase** |
|---|---|---|
| History shape | Keeps the real branching and a merge commit | Straight line; looks as if work happened in sequence |
| Rewrites commits? | No | Yes (new hashes) |
| Conflicts | Resolved once, in the merge commit | May need resolving for each replayed commit |
| Best for | Joining finished work to a shared branch; preserving context | Tidying **your own local** branch before sharing; updating a feature branch with `main` |
| Danger | Noisy history if overused | Breaks collaborators if you rewrite commits others already have |

**The golden rule of rebasing: never rebase commits that other people have already pulled.** Rebasing rewrites history; if someone else built work on the old commits, their copy and yours now disagree and the repair is painful. Rebase your private branch freely; do not rewrite shared branches such as `main`. A related safe tool is `git push --force-with-lease` (refuses to overwrite remote work you have not seen), used only on your own feature branches.

Many teams also offer **squash merge** on pull requests: all of a branch's commits are combined into one commit on `main`. It gives a clean history with one commit per change, at the cost of losing the intermediate steps.

### Undo, park and inspect

```bash
git stash                  # park uncommitted edits, working tree becomes clean
git stash list             # stash@{0}: WIP on exp-a: 20b09de A: lr 0.1
git stash pop              # bring them back
git restore README.md      # throw away uncommitted edits in one file (destructive)
git revert HEAD            # make a NEW commit that undoes the last commit (safe on shared branches)
```

```
[main 0d267d0] Revert "Add bad file"
```

| To undo... | Use | Notes |
|---|---|---|
| uncommitted edits in a file | `git restore <file>` | edits are gone, there is no undo |
| a file you staged by mistake | `git restore --staged <file>` | keeps your edits |
| the last commit message | `git commit --amend` | rewrites the commit: only before pushing |
| a commit already shared | `git revert <hash>` | adds a new commit; history intact |
| "I lost my commits" | `git reflog` | a local log of where HEAD has been; commits are rarely truly gone for a while |

`git reflog` is the safety net: even after a bad reset or rebase, the old commits are normally still reachable from the reflog for weeks (git cleans unreachable commits eventually). Other inspection commands worth knowing: `git diff` (changes not yet staged), `git diff --staged`, `git show <hash>`, `git blame <file>` (who last changed each line) and `git bisect` (binary search through history for the commit that introduced a bug, the same idea as binary search in the DSA track).

## 3. Conflicts: when git needs you

A **merge conflict** happens when two branches changed *the same lines* (or one deleted what the other edited) and git cannot choose. It is not an error in the repository; it is git asking a human. Here two experiment branches each created `config.py` with a different learning rate:

```bash
git switch exp-a
git merge exp-b
```

```
Auto-merging config.py
CONFLICT (add/add): Merge conflict in config.py
Automatic merge failed; fix conflicts and then commit the result.
```

The file now contains **conflict markers**:

```
<<<<<<< HEAD
lr = 0.1
=======
lr = 0.01
>>>>>>> exp-b
```

`git status -s` shows `AA config.py` ("added by both"). The part between `<<<<<<< HEAD` and `=======` is *your* side (the branch you are on); the part between `=======` and `>>>>>>> exp-b` is *theirs*.

**Resolving:** (1) open the file, (2) decide the correct result (you can keep one side, the other, or write something new, such as `lr = 0.05`), (3) **delete the three marker lines**, (4) `git add config.py`, (5) `git commit`. Afterwards:

```
*   4b71846 Merge exp-b, choose lr 0.05
|\  
| * efa7ad8 B: lr 0.01
* | 20b09de A: lr 0.1
|/  
* 64c3d93 Tune training
```

**What just happened:** the resolution is itself a commit with two parents, recorded in the history. If you panic halfway, `git merge --abort` puts everything back as it was before the merge (we ran it in the demo, and `git status` came back clean).

Tips that prevent most conflicts: keep branches **short-lived**, merge or rebase from `main` often so differences stay small, avoid reformatting whole files in unrelated changes, and talk to the person who edited the same area. A conflict in a **notebook** (`.ipynb`) is hard to read because the JSON includes outputs and counters; teams strip outputs before committing, or use a notebook-aware diff tool.

## 4. Branching strategies

A **branching strategy** is a team agreement on which branches exist, how long they live and how code reaches production. The choice is mostly about how often you release ([lesson 09](09_ci_cd_and_devops.md)).

```mermaid
flowchart TD
    subgraph GF["Git Flow"]
        M1["main: releases only"]
        D1["develop: integration"]
        F1["feature branches"]
        R1["release branches"]
        H1["hotfix branches"]
        F1 --> D1
        D1 --> R1
        R1 --> M1
        H1 --> M1
    end
    subgraph TB["Trunk-based"]
        M2["main (the trunk)"]
        S2["short-lived branches: hours to 2 days"]
        S2 --> M2
        FL["feature flags hide unfinished work"]
        FL -.-> M2
    end
```

| | **Git Flow** | **GitHub flow** | **Trunk-based development** |
|---|---|---|---|
| Long-lived branches | `main`, `develop` | `main` only | `main` (the trunk) only |
| Feature branches | long (days to weeks) | short, per pull request | very short (hours to a day or two), or none |
| Releases | cut from release branches, tagged | deploy `main` after merge | deploy `main` continuously; releases are tags or flags |
| Fits | versioned products with several supported versions (desktop, mobile, libraries) | web apps deployed often | teams practising continuous integration and delivery |
| Weakness | heavy, big-bang merges, slow feedback | needs good tests and review speed | needs strong automated tests and feature flags |

**Git Flow** was described by Vincent Driessen in 2010; he later noted it suits software with explicit versions and is a poor fit for continuously delivered web apps. **Trunk-based development** is what the DORA research links with high-performing delivery teams (lesson 09), because integrating small changes into one shared branch often means every merge is small, conflicts are rare and the code is always releasable. **Feature flags** (lesson 09) let unfinished work live on the trunk, switched off.

For a data team of two to ten people shipping notebooks, pipelines and a model service, the practical default is **GitHub flow**: short branches, pull requests, main always deployable.

## 5. Pull requests and code review

A **pull request** (PR; **merge request** on GitLab) proposes merging a branch into another and opens a discussion. Alongside automated checks ([lesson 09](09_ci_cd_and_devops.md)), a human **code review** is how a team spreads knowledge, catches defects and keeps the design consistent. Google's engineering guide frames the goal as improving the overall health of the code over time, not achieving perfection.

**For the author**

- Keep PRs **small and focused**: one idea, ideally a few hundred changed lines at most. Large PRs get skimmed; small ones get real review.
- Write a description: what changed, why, how you tested it, anything the reviewer should look at first. Link the ticket.
- Review your own diff first, and make sure the automated checks pass before asking others.
- Respond to every comment; do not take it personally. Push follow-up commits, or squash when approved.

**For the reviewer**

- Review within a working day if you can; slow review is the biggest cost of the process.
- Look at: correctness and edge cases, tests, readability and naming, design fit, security and privacy, performance where it matters.
- Separate **blocking** issues from **nits** ("nit: ..." for taste) and from questions. Explain *why*, and suggest a fix.
- Criticise the code, not the person ("this function does two things" rather than "you wrote a mess"). Say what is good as well.
- Approve when the change *improves* the code base, even if you would have written it differently.

```mermaid
sequenceDiagram
    participant A as Author
    participant G as Git host
    participant CI as CI checks
    participant R as Reviewer
    A->>G: push branch, open pull request
    G->>CI: run tests, linters
    CI-->>G: pass or fail
    G->>R: request review
    R-->>A: comments and requested changes
    A->>G: push fixes
    R->>G: approve
    G->>G: merge (squash, rebase or merge commit)
```

*Reading the diagram:* CI runs before a human spends time; review is a loop; merge happens only after both are green. A **protected branch** setting on the host enforces this: nobody pushes to `main` directly, and merging needs passing checks and an approval.

## 6. Git habits for data and ML projects

- **Commit code, not big data.** Git stores every version of every file forever; a 2 GB CSV committed once stays in the history even after deletion. Use a **`.gitignore`** (for example `*.log`, `data/raw/`, `.venv/`, `__pycache__/`) and keep data in object storage, or use a tool built for data versioning (as of November 2026, DVC and Git LFS are common; see their documentation).
- **Never commit secrets** (API keys, passwords, tokens). A key in history must be treated as **leaked** and rotated, even if you delete the file in a later commit, because the history still holds it. Use environment variables or a secrets manager, and a `.env` file that is ignored.
- **Notebooks:** strip outputs before commit (for example with `nbstripout`, as of November 2026) or accept noisy diffs; prefer moving logic into `.py` modules and keeping notebooks thin.
- **Tag releases and models.** `git tag v1.2.0` gives a stable name to a commit; record the commit hash with every trained model so you can reproduce it.
- **Small, atomic commits.** "Add feature, reformat repo and bump library" is three commits. Atomic commits make `git bisect` and `git revert` work well.
- **`.gitignore` demo.** In our demo repository, adding the line `*.log` to `.gitignore` made `git status -s` list only `?? .gitignore`, and the untracked `scratch.log` disappeared from the list.

## Visualize it

Where a team's work lives at one moment under GitHub flow, as a commit graph:

```mermaid
gitGraph
    commit id: "v1.0 deployed"
    branch fix/null-prices
    branch feature/new-metric
    checkout fix/null-prices
    commit id: "Handle null prices"
    checkout main
    merge fix/null-prices id: "PR 41 merged"
    checkout feature/new-metric
    commit id: "Add metric"
    commit id: "Add tests"
    checkout main
    merge feature/new-metric id: "PR 42 merged"
    commit id: "Deploy"
```

*Reading the plot:* each feature or fix is a short side line that returns to `main` through a pull request; `main` never stops being releasable. Compare this with the Git Flow picture, where a `develop` line would sit between feature branches and `main`, and with trunk-based development, where the side lines would be even shorter.

## Common mistakes

- **Committing with `git add .` blindly.** It stages logs, data, secrets and half-finished files. Run `git status` and `git diff --staged` first, and keep a good `.gitignore`.
- **Committing secrets or large data files.** They live in history forever. Ignore them from the start; if one leaks, rotate the key (deleting the file is not enough).
- **Rewriting shared history.** Rebasing or force-pushing a branch others use breaks their copies. Rebase only your private work; use `git revert` on shared branches; if you must force-push your own branch, use `--force-with-lease`.
- **Working on `main` directly.** One bad commit then goes straight to the team. Branch for every change and protect `main`.
- **Huge, long-lived branches.** They diverge, conflict heavily and get reviewed badly. Integrate small changes often.
- **Vague commit messages** such as "fix", "update", "wip". Future you cannot search or bisect them. Write an imperative summary line, and the reason in the body.
- **Resolving conflicts by keeping "mine" without reading.** You may silently delete a colleague's fix. Read both sides, run the tests, then commit.
- **Fearing git after a mistake.** Almost everything is recoverable: `git reflog` shows where you were. Stop, do not run random commands, look at `git status` and `git reflog`.
- **Not pulling before pushing.** The push is rejected because the remote has new commits. `git fetch`, then merge or rebase, run the tests, then push.
- **Treating review as gatekeeping.** Reviews that nit-pick style (which a formatter or linter should handle) waste time. Automate the mechanical rules, review the meaning.

## Interview corner

**Q1. What is the difference between `git merge` and `git rebase`?**

<details><summary>Answer</summary>

Both integrate changes from one branch into another. **Merge** joins the histories with a new merge commit that has two parents; nothing is rewritten and the true branching is kept. **Rebase** replays your commits on top of the target branch, creating new commits with new hashes and a linear history. Use merge for shared branches and finished work; use rebase to tidy or update your own local branch. Never rebase commits that others have already pulled.
</details>

**Q2. What is a branch in git, really? Why are branches cheap?**

<details><summary>Answer</summary>

A branch is just a **named pointer to a commit**, stored in a tiny file. Creating one copies nothing; committing on it moves the pointer forward. That is why branching and switching are nearly instant, and why git encourages a branch per piece of work.
</details>

**Q3. How do you undo a commit that has already been pushed to a shared branch?**

<details><summary>Answer</summary>

Use `git revert <hash>`, which adds a **new commit** that reverses the change and leaves history intact, so collaborators can simply pull it. Resetting the branch and force-pushing would rewrite shared history and break other people's work, so avoid it on shared branches.
</details>

**Q4. You committed an API key and pushed it. What do you do?**

<details><summary>Answer</summary>

Treat the key as compromised: **revoke or rotate it immediately** at the provider. Then remove it from the code and load it from an environment variable or secrets manager. Rewriting history (for example with `git filter-repo`) can remove it from the repository, but copies and forks may already exist, so rotation is the essential step. Add a pre-commit secret scanner to prevent a repeat.
</details>

**Q5. Compare Git Flow and trunk-based development. Which would you pick for a web service deployed several times a day?**

<details><summary>Answer</summary>

Git Flow uses long-lived `develop` and release branches, which suits products with explicit versions but delays integration and produces big merges. Trunk-based development has everyone merging small changes to one trunk, at least daily, with automated tests and feature flags protecting production; it supports continuous delivery and is associated by DORA research with better delivery performance. For a service deployed many times a day I would choose trunk-based (or GitHub flow with very short branches).
</details>

**Q6. What makes a good pull request and a good code review?**

<details><summary>Answer</summary>

A good PR is **small and focused**, has a clear description (what, why, how tested), and passes automated checks before review. A good review is **prompt**, focuses on correctness, tests, design, readability and security, separates blocking issues from nits, explains reasons, is respectful, and approves a change that improves the code base even if it is not how the reviewer would write it. Mechanical style belongs to automated tools.
</details>

**Q7. Explain the git index (staging area). Why does it exist?**

<details><summary>Answer</summary>

The index holds the exact content of the **next commit**. `git add` copies the current version of a file (or parts of it, with `git add -p`) into it; `git commit` records it. It lets you assemble clean, focused commits from a messy working tree, for example committing a bug fix separately from a formatting change you made along the way.
</details>

## Exercises

Work in a scratch folder (never inside a repository you care about). Each exercise has a model answer.

### Exercise 1 — read the graph (easy)

Given this output, how many commits are on `feature` that are not on `main`, which commit is the merge-base (common ancestor), and was a merge or a fast-forward likely used?

```
* c4 Add tests        (feature)
* c3 Add loader
| * c5 Fix typo       (main)
|/
* c2 Add config
* c1 Initial commit
```

<details><summary>Solution</summary>

Two commits (`c3`, `c4`) are only on `feature`; `main` has one extra commit (`c5`). The merge-base is `c2`. Because both lines moved since `c2`, a fast-forward is impossible: merging needs a merge commit (or a rebase of `feature` onto `main` first, after which a fast-forward would be possible).
</details>

### Exercise 2 — which command? (easy)

Which single command (or pair) do you use to: (a) see what you changed but have not staged; (b) save work in progress without committing so that you can switch branch; (c) discard your edits to `notes.txt`; (d) undo a pushed commit safely; (e) find the commit that introduced a bug; (f) see where `HEAD` has been after a bad rebase?

<details><summary>Solution</summary>

(a) `git diff`. (b) `git stash` (later `git stash pop`). (c) `git restore notes.txt`. (d) `git revert <hash>`. (e) `git bisect` (mark a good and a bad commit; git tests the midpoints). (f) `git reflog`.
</details>

### Exercise 3 — resolve a conflict (medium)

A file contains:

```
<<<<<<< HEAD
timeout = 30
retries = 3
=======
timeout = 60
>>>>>>> feature/slow-network
```

Your side added `retries`; the other side raised the timeout. What should the result be, what do you do after editing, and why is "keep mine" wrong?

<details><summary>Solution</summary>

Both changes are wanted: `timeout = 60` and `retries = 3` (keeping the lines in a sensible order). Delete the three marker lines, run the tests, then `git add` the file and `git commit` to finish the merge. "Keep mine" would silently drop the other branch's timeout change; "keep theirs" would lose `retries`.
</details>

### Exercise 4 — choose a strategy (medium)

Team A ships a mobile app through app stores and must support the last two major versions. Team B runs an internal dashboard deployed on every merge. Which branching strategy for each, and why?

<details><summary>Solution</summary>

Team A: **Git Flow** or a release-branch model, because several released versions need fixes (hotfix branches for each supported release) and releases are infrequent and versioned. Team B: **GitHub flow or trunk-based**, because every merge deploys; short branches and fast review keep the feedback loop tight, and feature flags hide unfinished work.
</details>

### Exercise 5 — the leaked file (hard)

A teammate committed `data/customers.csv` (800 MB, personal data) three commits ago and pushed it to the shared `main`. List the steps you would take, in order, and which are about the repository and which about people and process.

<details><summary>Solution</summary>

(1) Tell the owner and the security or privacy contact at once: personal data in a repository is an incident, whatever git does. (2) Stop others from pulling more copies if possible (pause branch protections, notify the team). (3) Remove the file from the history with a history-rewriting tool such as `git filter-repo`, then force-push `main` (coordinated: everyone must re-clone or reset, since this is the one justified rewrite of shared history), and ask the host to purge cached views and forks. (4) Add `data/` to `.gitignore` and a pre-commit check on file size and patterns. (5) Rotate any credentials found in the data or history. (6) Record what happened and fix the process: data in controlled storage, never in the repository. Steps 1, 2, 5 and 6 are people and process; 3 and 4 are the repository.
</details>

### Exercise 6 — design the review policy (hard)

Your five-person data team ships a model API weekly and keeps having broken `main` builds and 5-day reviews. Propose a policy: branches, PR size, review time, required checks, and one metric you would track to see whether it works.

<details><summary>Solution</summary>

Branches: GitHub flow with short-lived branches off `main`, `main` protected (no direct pushes). PRs: under about 300 changed lines, one purpose, a template asking what/why/how tested. Required checks before review: tests, a linter and formatter, and a data-validation test ([lesson 08](08_testing_and_quality.md)); merging is blocked while red. Review: one approval from a teammate (two for model or schema changes), a team agreement to respond within one working day, with a nit/blocking convention. Squash merge for a readable history. Metric: **review turnaround time** (time from opening to merge) and the **percentage of `main` commits that fail the build**; both should fall within a month. If they do not, the PRs are probably still too big.
</details>

## Recap

- Git stores **commits as snapshots in a DAG**; a **branch is a movable name** pointing at a commit; `HEAD` is where you are.
- Changes flow **working tree, index, repository, remote**; use `git status` and `git diff` constantly.
- **Merge** keeps true history with a merge commit; **rebase** replays commits into a straight line with new hashes. **Never rewrite history others have pulled.**
- Undo safely: `restore` (uncommitted), `revert` (shared commits), and `reflog` as the safety net.
- A **conflict** is git asking a human: read both sides, edit, remove markers, `add`, `commit`; `merge --abort` is always available.
- Prefer **short-lived branches**: GitHub flow or trunk-based development for frequently deployed software; Git Flow for versioned products.
- **Small, well-described PRs and prompt, kind reviews** are the heart of collaboration; automate style and checks.
- Keep **data, secrets and outputs out of git**; tag releases and record the commit with every model.

## Go deeper

- [Pro Git (free book)](https://git-scm.com/book/en/v2) — the standard reference; chapters 1 to 3 (basics, branching) and 7 (tools such as reset and reflog) repay a second read.
- [Git documentation — reference manual](https://git-scm.com/docs) — every command and option, including `git-rebase` and `git-bisect`.
- [Learn Git Branching](https://learngitbranching.js.org/) — an interactive visual sandbox for commits, branches, merges and rebases.
- [Trunk Based Development](https://trunkbaseddevelopment.com/) — a full description of the practice, with branching models and feature flags.
- [Software Engineering at Google — Code Review](https://abseil.io/resources/swe-book/html/ch09.html) — chapter 9 on why and how Google reviews code.
- [Google Engineering Practices — The Standard of Code Review](https://google.github.io/eng-practices/review/reviewer/standard.html) — the rule "approve if it improves overall code health".
- [Atlassian — Merging vs. rebasing](https://www.atlassian.com/git/tutorials/merging-vs-rebasing) — a clear walkthrough of the trade-offs and the golden rule.

**Next:** [lesson 08 — Testing and quality](08_testing_and_quality.md).
