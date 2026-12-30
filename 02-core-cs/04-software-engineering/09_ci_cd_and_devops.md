# CI/CD and DevOps — pipelines, environments, safe deployment strategies and the DORA metrics

**02 · Core CS › Software engineering · Lesson 09** · ~80 min · Level: Core · Prerequisites: [lesson 07 — Git and collaboration](07_git_and_collaboration.md), [lesson 08 — Testing and quality](08_testing_and_quality.md) · updated: 2026-11-20

## What you'll learn

- Explain **continuous integration (CI)**, **continuous delivery** and **continuous deployment**, and how they differ.
- Describe the stages of a **pipeline** (build, test, package, deploy) and what an **artifact** is.
- Read and write a minimal **GitHub Actions** workflow.
- Explain **environments** (dev, staging, production) and why configuration and secrets live outside the code.
- Compare **rolling**, **blue-green** and **canary** deployments, and explain how **feature flags** and **rollbacks** reduce risk.
- Explain **infrastructure as code (IaC)** and containers at the idea level.
- State the **DORA metrics**, name the report year they come from, and explain what they measure.
- Describe what changes for **ML systems** (MLOps).

## Big picture

For decades, releasing software was a rare, stressful event: weeks of merging, a manual checklist, a weekend deployment, and a hope that nothing broke. The pain grows with the gap between releases, because big releases contain many changes and any of them may be the culprit. **DevOps** is a set of practices and a culture that closes the gap between **development** (making change) and **operations** (running the system): shared ownership, automation, and fast feedback. **CI/CD** is the automation core: every change is built, tested and made releasable automatically, in small steps.

An analogy: **a factory assembly line with quality gates**. Every part that arrives (a commit) goes through the same automated stations (compile, test, scan, package). A defect is stopped at the station where it appears, not found by a customer. The line is the same every time, so releasing is boring, and boring is the goal.

| Old way | CI/CD way |
|---|---|
| Release every few months | Release every day, or every commit |
| "Works on my machine" | One automated, identical build for everyone |
| Manual, written checklist | The checklist *is* the pipeline, version-controlled |
| Big-bang changes, big failures | Small changes, small, easy-to-undo failures |
| Developers throw code over the wall to operations | The team that builds it also runs it ("you build it, you run it") |

This lesson uses ideas from earlier lessons: version control and trunk-based development ([lesson 07](07_git_and_collaboration.md)), automated tests ([lesson 08](08_testing_and_quality.md)), and the iterative and agile delivery models (lessons 01 and 02).

## 1. CI, continuous delivery and continuous deployment

Three terms, often muddled:

- **Continuous integration (CI):** developers merge small changes into the shared main branch **at least daily**, and every merge triggers an automated **build and test** run. The point is not a server, it is the habit: integrate early so conflicts and breakages are small, and keep the main branch always **green** (passing). A red main branch is the team's top priority to fix.
- **Continuous delivery (CD):** every change that passes the pipeline is **ready to release** at any time, through an automated path to production. A person (or a business decision) still presses the button.
- **Continuous deployment:** one step further: every change that passes the pipeline is **released to production automatically**, with no manual approval.

| | CI | Continuous delivery | Continuous deployment |
|---|---|---|---|
| Automated | build and test | build, test, package, deploy to staging, release-ready | everything, including production |
| Human step before production | n/a | yes, a deliberate decision | none |
| Needs | good tests | CI plus deployment automation and environments | all of that, plus strong tests, monitoring and fast rollback |

"CD" in the abbreviation can mean either of the last two; say which you mean.

## 2. The pipeline and its artifacts

A **pipeline** is a sequence of automated **stages**, each of which must pass for the next to run. A typical one:

```mermaid
flowchart TD
    C["Commit or pull request"] --> B["Build"]
    B --> T["Test: unit, then integration"]
    T --> Q["Quality gates: lint, types, security scan"]
    Q --> P["Package: build artifact"]
    P --> S["Deploy to staging"]
    S --> A["Acceptance and smoke tests"]
    A --> G{"Approval or automatic gate"}
    G --> D["Deploy to production"]
    D --> M["Monitor"]
    M -->|"alert"| R["Roll back"]
```

*Reading the diagram:* the left half is **CI** (runs on every change, must be fast, often under ten minutes); the right half is **delivery**. Cheap checks come first so failures are reported quickly ("fail fast"). Monitoring closes the loop: if the new version misbehaves, the pipeline or a person rolls back.

Key ideas:

- **Build once, deploy many.** Build the **artifact** once, then promote the *same* artifact through staging and production. If you rebuild for each environment, you are no longer testing what you ship. An **artifact** is the packaged, versioned output of a build: a Python wheel, a JAR file, a container image, a trained model file. Artifacts are stored in a **registry** (a container registry, a package index, a model registry) and are identified by a version or the commit hash.
- **The pipeline is code.** It lives in the repository as a configuration file (`.github/workflows/*.yml` for GitHub Actions, `.gitlab-ci.yml`, `Jenkinsfile`), is reviewed like any code, and changes with the code it builds.
- **Fast and reliable.** A slow or flaky pipeline gets bypassed. Cache dependencies, run independent jobs in parallel, run the quickest tests first ([lesson 08](08_testing_and_quality.md)'s pyramid).
- **Fail loudly, fix immediately.** A broken build blocks the team; the person who broke it fixes or reverts it first.
- **Branch protection** ([lesson 07](07_git_and_collaboration.md)) requires the pipeline to pass before merging.

### A minimal GitHub Actions workflow

This example is **not part of this repository**; it shows the shape of a real pipeline for a Python project (parsed successfully as YAML while writing this lesson, but not executed on GitHub). Action version tags change over time: as of November 2026, check the Marketplace page of each action for the newest major version.

```yaml
name: ci

on:
  pull_request:
  push:
    branches: [main]

jobs:
  test:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        python-version: ["3.12", "3.13"]
    steps:
      - uses: actions/checkout@v6
      - uses: actions/setup-python@v6
        with:
          python-version: ${{ matrix.python-version }}
          cache: pip
      - run: pip install -r requirements.txt pytest
      - run: pytest -q

  build-image:
    needs: test
    if: github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    permissions:
      contents: read
      packages: write
    steps:
      - uses: actions/checkout@v6
      - run: docker build -t ghcr.io/example-org/churn-api:${{ github.sha }} .
      - run: echo "${{ secrets.GITHUB_TOKEN }}" | docker login ghcr.io -u "$GITHUB_ACTOR" --password-stdin
      - run: docker push ghcr.io/example-org/churn-api:${{ github.sha }}
```

**What just happened:** reading top to bottom:

- `on:` is the **trigger**: every pull request, and every push to `main`.
- `jobs:` are units of work; each runs on a fresh **runner** (a virtual machine, here `ubuntu-latest`). Jobs run in parallel unless one `needs:` another.
- `strategy.matrix` runs the `test` job **twice**, once per Python version: a cheap way to check compatibility.
- `steps:` run in order. `uses:` pulls a reusable **action** (check out the code, install Python with caching); `run:` executes a shell command (install, then `pytest -q`).
- `build-image` runs only if `test` passed (`needs: test`) and only on `main` (`if:`). It builds a container image tagged with the **commit hash** (`github.sha`), so every artifact traces back to a commit, then pushes it to a registry.
- `${{ secrets.GITHUB_TOKEN }}` reads a **secret** stored in the platform, never in the file. `permissions:` gives the job the least privilege it needs.

(`example-org` and `churn-api` are placeholders.) A real pipeline would add a lint step, a security and dependency scan, and a deploy job; see the "Go deeper" links.

## 3. Environments, configuration and secrets

An **environment** is a place where the software runs. A common ladder:

| Environment | Purpose | Data | Who uses it |
|---|---|---|---|
| **Local / dev** | Write and try code | fake or tiny samples | one developer |
| **CI** | Run automated checks | test fixtures | the pipeline |
| **Staging** (pre-production) | Final rehearsal, as close to production as possible | anonymised or synthetic | testers, product, the pipeline |
| **Production** | Real users | real, sensitive | everyone, so changes must be careful |

Rules that keep this safe:

- **Same artifact, different configuration.** What differs between environments (database URLs, feature switches, API endpoints) is **configuration** supplied from outside, for example environment variables (this is the "config" factor in the *Twelve-Factor App* method). The code does not change.
- **Secrets never go in the repository** ([lesson 07](07_git_and_collaboration.md)). Use the platform's secret store or a dedicated secrets manager, give each environment its own credentials, and give each job the least access it needs.
- **Staging should resemble production**, or it gives false confidence: same artifact, same infrastructure definition, similar data volume and shape.
- **Production data stays in production.** Copying it into dev violates privacy rules, so use anonymised or synthetic data.

## 4. Deployment strategies

Deploying is the riskiest moment. Strategies differ in **how many users see the new version, and how fast you can go back**.

```mermaid
flowchart TD
    subgraph RU["Rolling"]
        direction TB
        R1["v1 v1 v1 v1"] --> R2["v2 v1 v1 v1"] --> R3["v2 v2 v1 v1"] --> R4["v2 v2 v2 v2"]
    end
    subgraph BG["Blue-green"]
        direction TB
        B1["Blue: v1 live, Green: v2 idle"] --> B2["Test green, then switch the router"] --> B3["Green live, Blue kept for rollback"]
    end
    subgraph CA["Canary"]
        direction TB
        C1["v1 serves 100 percent"] --> C2["v2 gets 5 percent, watch metrics"] --> C3["25, 50, 100 percent, or abort"]
    end
```

| Strategy | How it works | Pros | Cons |
|---|---|---|---|
| **Recreate** | Stop v1, start v2 | simplest | downtime |
| **Rolling** | Replace instances a few at a time | no downtime, no spare capacity needed | two versions run together (must be compatible); rollback means rolling back again |
| **Blue-green** | Two full environments; switch traffic from blue (old) to green (new) in one step | instant switch and instant rollback | needs double capacity; database changes need care |
| **Canary** | Send a small share of real traffic to the new version, watch metrics, then increase | limits the blast radius; tests on real traffic | needs good monitoring and traffic control; slower |
| **Shadow** | Copy real traffic to the new version without returning its answers | tests under real load with no user impact | double the work; side effects must be avoided |

*Reading the diagram:* in the rolling lane the old and new versions coexist while the update moves through; in blue-green the new version waits fully ready and the *router* flips; in canary a small slice of real users goes first and the decision to continue is based on measured error rates and latency. Many teams use canary releases combined with automated checks: if the error rate of the canary exceeds a threshold, the rollout is aborted automatically.

### Feature flags

A **feature flag** (or feature toggle) is a runtime switch: `if flags.is_on("new_checkout", user): ... else: ...`. Flags **separate deploying code from releasing a feature**. You can merge unfinished work to the trunk switched off (supporting trunk-based development, [lesson 07](07_git_and_collaboration.md)), turn a feature on for 1% of users, for staff only, or for one country, and turn it off in seconds without a deploy if it misbehaves (a **kill switch**). Costs: flags are code paths to test and **must be removed** when the rollout is done, or they pile up as debt. Name an owner and a removal date when creating one.

### Rollback, roll-forward and database changes

Always know how to go back. A **rollback** redeploys the previous artifact (instant with blue-green or flags). Sometimes it is safer to **roll forward**: ship a quick fix. Database schema changes are the hard part because data cannot be rolled back like code. Use the **expand and contract** pattern: first *expand* (add the new column, keep the old one, code works with both), deploy, migrate data, then *contract* (remove the old column in a later release). This keeps old and new versions of the code working against the same database during a rolling or canary release.

## 5. Infrastructure as code and containers

**Infrastructure as code (IaC)** means describing servers, networks, databases and permissions in **version-controlled files** that tools turn into real infrastructure, instead of clicking in a console. Benefits: the environment is **reproducible** (staging can be built from the same definition as production), **reviewable** (a pull request shows exactly what will change), **auditable** and **recoverable** (rebuild after a disaster). The approach is usually **declarative**: you state the desired end state and the tool works out the steps. As of November 2026, widely used tools include Terraform and OpenTofu, Pulumi, and the clouds' own template languages; Kubernetes manifests apply the same idea to running applications. A learning rule: never change production by hand; if you must, record the change in code afterwards, because manual drift is what IaC prevents.

A **container** packages an application with its dependencies and runs it isolated from other processes on a shared operating system kernel (the namespaces and cgroups of [the OS lesson on containers](../02-operating-systems/10_os_for_data_and_ml_engineers.md)). A **container image** built by the pipeline is an ideal artifact: the same image runs on a laptop, in CI, in staging and in production, which removes most "works on my machine" problems. An orchestrator such as Kubernetes starts, scales and replaces containers and implements rolling and canary updates.

## 6. DORA metrics: measuring delivery performance

How do you know whether your delivery process is good? The **DORA** research programme (DevOps Research and Assessment, now part of Google Cloud) has surveyed tens of thousands of professionals every year since 2014 and published the *Accelerate State of DevOps* reports, with the book *Accelerate* (Forsgren, Humble, Kim, 2018) as the best-known summary. It found that a small set of measures of delivery performance predict organisational performance, and that speed and stability are **not** a trade-off: the best teams are good at both.

The classic **four key metrics** (promoted from 2014 to the 2023 reports) were: **deployment frequency**, **lead time for changes**, **change failure rate** and **time to restore service**. From the **2024 report** the research reorganised the measures into **five**, which are still the metrics on the DORA site as of November 2026 (the 2025 report, *State of AI-assisted Software Development*, keeps this framing but replaced the old performance tiers with team "archetypes"):

| Group | Metric | Plain-language meaning |
|---|---|---|
| **Throughput** | **Change lead time** | How long from a change being committed to it running in production |
| **Throughput** | **Deployment frequency** | How often you deploy to production |
| **Throughput** | **Failed deployment recovery time** | How long it takes to recover from a deployment that failed and needed immediate action |
| **Instability** | **Change fail rate** | The share of deployments that need immediate intervention (rollback, hotfix) |
| **Instability** | **Deployment rework rate** | The share of deployments that are unplanned, triggered by a production incident |

(Older articles name the second throughput metric "time to restore service" or "mean time to recovery" and list only four metrics; that is the pre-2024 wording. Check the current definitions on dora.dev, linked below, as DORA refines them.)

How to use them:

- **Measure the system, not the people.** Using them to rank individuals or teams against each other invites gaming (Goodhart's law, [lesson 06](06_data_science_project_lifecycle.md)). Use them to see *your own trend* and find bottlenecks.
- **Both groups together.** Pushing frequency up while ignoring change fail rate is just breaking things faster.
- **They are lagging indicators.** The capabilities behind them (trunk-based development, small batches, test automation, loosely coupled architecture, a good developer experience) are what you actually improve.
- **Where the data comes from:** deployment frequency and lead time from the pipeline and version control; failures and recovery from the incident tracker.

A worked example, with invented numbers: a team deploys 40 times in a month, 6 of those needed a rollback or hotfix, and 3 deployments were unplanned fixes for incidents. Change fail rate is 6 / 40 = 15%; deployment rework rate is 3 / 40 = 7.5%; deployment frequency is about once per working day. If the median time from commit to production is 2 days, that is the lead time to attack (probably slow review or a slow pipeline), not the deployment frequency.

## 7. DevOps culture and reliability

DevOps is as much about people as tools:

- **Shared ownership** ("you build it, you run it"): the team that writes a service is on call for it, so reliability is designed in.
- **Small batches and fast feedback**, the same agile principles from lessons 01 and 02, applied all the way to production.
- **Observability** (logs, metrics, traces) so you can ask new questions about a running system, not only watch for known failures.
- **Blameless postmortems**: after an incident, ask how the *system* allowed it, and end with concrete actions. Blame hides information.
- **SRE (site reliability engineering)**, Google's approach to operating services, adds measurable reliability targets: an **SLI** (service level indicator: a measurement, such as the share of requests answered in under 300 ms), an **SLO** (objective: a target for it, say 99.9% over 30 days) and an **error budget** (the allowed unreliability, 0.1% here). While the budget remains you may ship fast; when it is spent, you slow down and fix reliability. This turns the speed-versus-stability argument into a shared number. The free Google SRE books are linked below.
- **DevSecOps**: security checks (dependency scanning, secret scanning, container scanning) built into the pipeline, not a final gate.

## 8. CI/CD for data and ML (MLOps)

Software has one thing that changes (code); an ML system has three: **code, data and model**. MLOps extends CI/CD to all three:

| Software CI/CD | ML addition |
|---|---|
| Test the code | Also **validate the data** (schema, drift, quality) and test feature code ([lesson 08](08_testing_and_quality.md)) |
| Build an artifact | Train a model and store it, with its metrics, data version and code version, in a **model registry** |
| Gate on tests | Gate on **model quality**: it must beat the current production model and the baseline on a fixed evaluation set |
| Deploy | Deploy the model as an API or a batch job; use **shadow** and **canary** deployments to compare it with the old model on live traffic |
| Monitor errors and latency | Also monitor **data drift**, prediction drift and the business metric ([lesson 06](06_data_science_project_lifecycle.md)) |
| A code change triggers the pipeline | Triggers also include **new data** and **drift alerts**: continuous **training** |

The central idea from Google's MLOps guidance is automating the *training pipeline itself*, so a new model can be produced and validated without a person running a notebook. The handoff checklist of lesson 06 is the manual version of this pipeline.

## Visualize it

How the DORA metrics map to the pipeline stages, and where each is measured:

```mermaid
flowchart TD
    CM["Commit"] -->|"change lead time starts"| PL["Pipeline: build, test, package"]
    PL --> DP["Deploy to production"]
    DP -->|"change lead time ends, deployment counted"| LV["Live"]
    LV --> OK{"Deployment healthy?"}
    OK -->|"yes"| NEXT["Next change"]
    OK -->|"no: rollback or hotfix"| FAIL["Counts toward change fail rate"]
    FAIL --> REC["Recovery: failed deployment recovery time"]
    REC --> NEXT
```

*Reading the diagram:* lead time is the clock from commit to production; deployment frequency counts arrivals at the "Deploy" box per period; a deployment that needs a rollback or hotfix adds to the change fail rate, and the time spent in the recovery box is the recovery time. Improve the first two by shrinking batch size and automating the pipeline; improve the others by testing, canary releases, flags and fast rollback. Notice that the very same practices raise throughput and lower instability, which is the finding that made DORA famous.

## Common mistakes

- **A slow, flaky pipeline.** Developers stop waiting and stop trusting it. Parallelise, cache, put fast tests first, fix flaky tests ([lesson 08](08_testing_and_quality.md)).
- **Rebuilding for each environment.** You then ship something that was never tested. Build one artifact and promote it with different configuration.
- **Secrets in the repository or in pipeline logs.** Use the secret store, mask values in logs, rotate any leaked key.
- **"CI" without integration.** Long-lived branches that merge once a month with a build server are not continuous integration. Merge small changes at least daily.
- **Ignoring a red main branch.** One red build normalised leads to many. Fix or revert at once.
- **No rollback plan.** Deploy buttons without an undo button. Practise rollback, and use expand-and-contract for database changes.
- **Feature flags that never die.** Old flags multiply code paths and bugs. Give each an owner and a removal date.
- **Using DORA metrics as a scoreboard for individuals.** It breeds gaming and fear. Use them as a team's mirror for system improvement.
- **Staging that does not resemble production.** Different versions, no data volume, no real config: green in staging, red in production.
- **Manual changes to production.** The next deployment overwrites them or the environment drifts. Change infrastructure only through code.
- **Treating ML models as "just code".** Without data validation, model gates and drift monitoring, a model can degrade silently after a perfectly green pipeline.

## Interview corner

**Q1. What is the difference between continuous integration, continuous delivery and continuous deployment?**

<details><summary>Answer</summary>

**CI**: developers merge small changes to the main branch frequently and every merge is built and tested automatically. **Continuous delivery**: every change that passes the pipeline is automatically prepared and kept releasable, but a human decides when to release. **Continuous deployment**: every passing change is released to production automatically with no manual step. Each builds on the previous one and needs stronger tests and monitoring.
</details>

**Q2. Design a CI/CD pipeline for a Python web service.**

<details><summary>Answer</summary>

On each pull request: install dependencies (cached), lint and type-check, run unit tests, then integration tests, plus a dependency and secret scan; all required before merge via branch protection. On merge to main: build a container image once, tag it with the commit hash, push it to a registry, deploy it to staging, run smoke and acceptance tests, then promote the same image to production with a canary or blue-green strategy, watching error rate and latency, with automatic rollback. Configuration and secrets come from the environment, not the image; infrastructure is defined as code; the pipeline is itself in the repository.
</details>

**Q3. Compare blue-green and canary deployments.**

<details><summary>Answer</summary>

**Blue-green** keeps two complete environments and switches all traffic at once from old to new; rollback is an instant switch back, but it needs double capacity and the switch exposes everyone at once. **Canary** sends a small percentage of real traffic to the new version first and increases it as metrics stay healthy; it limits the number of users affected by a bad release and tests on real traffic, but needs good monitoring, traffic splitting and more time. Both need database changes to stay compatible with old and new code.
</details>

**Q4. What are feature flags and what are the risks?**

<details><summary>Answer</summary>

Runtime switches that decouple **deploying** code from **releasing** a feature: you can merge unfinished work, release to a percentage or group of users and turn it off instantly. Risks: every flag doubles the paths to test, stale flags accumulate as technical debt, flag configuration can itself be a point of failure or security risk, and flagged-off code can still have bugs. Mitigate with owners, expiry dates, clean-up tasks and tests for both states.
</details>

**Q5. What are the DORA metrics and how would you use them?**

<details><summary>Answer</summary>

DORA's software-delivery metrics, as of the 2024 and later reports, are five: **change lead time**, **deployment frequency** and **failed deployment recovery time** (throughput), and **change fail rate** and **deployment rework rate** (instability). The earlier "four keys" were deployment frequency, lead time for changes, change failure rate and time to restore service. I would use them to track my own team's trend and find bottlenecks, not to compare or rank teams or individuals, and I would look at throughput and stability together, since DORA's research finds that the best teams do well on both.
</details>

**Q6. What is infrastructure as code and why use it?**

<details><summary>Answer</summary>

Defining infrastructure (servers, networks, databases, permissions) in version-controlled, machine-readable files applied by a tool. It makes environments reproducible and consistent (staging matches production), reviewable through pull requests, auditable, and quickly rebuildable after a failure, and it prevents configuration drift from manual changes. Declarative tools (Terraform, OpenTofu, Kubernetes manifests) describe the desired state and compute the changes.
</details>

**Q7. How would CI/CD for an ML model differ from CI/CD for a normal service?**

<details><summary>Answer</summary>

There are three changing inputs, code, data and model. The pipeline also validates data, trains and evaluates the model automatically, gates on model quality against a baseline and the production model, stores the model with its metadata in a registry, deploys with canary or shadow comparison, and monitors drift and the business metric after launch. Retraining can be triggered by new data or drift, not only by a code commit.
</details>

**Q8. Situational: a deployment broke production. What do you do in the first 15 minutes, and afterwards?**

<details><summary>Answer</summary>

First **stop the damage**: roll back to the last good artifact or turn off the feature flag, rather than debugging live; communicate in the incident channel and to stakeholders. Confirm recovery with the monitoring. Then investigate with logs and metrics, and write a **blameless postmortem**: timeline, root causes (including why tests and gates did not catch it), and concrete actions (a new test, a better canary check, a faster rollback). Track the incident in the change fail rate and recovery time.
</details>

## Exercises

Design and reasoning exercises; nothing here needs a network.

### Exercise 1 — name the practice (easy)

Which term fits: (a) every commit is built and tested automatically; (b) a passing change is released to production with no human click; (c) 5% of users get the new version while metrics are watched; (d) two identical production environments and a router switch; (e) a runtime switch that hides unfinished work?

<details><summary>Solution</summary>

(a) Continuous integration. (b) Continuous deployment. (c) Canary release. (d) Blue-green deployment. (e) Feature flag (toggle).
</details>

### Exercise 2 — read the workflow (easy)

In the example workflow, what happens when someone opens a pull request? What happens when the PR is merged? Why is the image tagged with `github.sha`?

<details><summary>Solution</summary>

On a pull request only `test` runs (twice, once per Python version); `build-image` is skipped because its `if` requires the `main` branch. After the merge, a push to `main` runs `test` and, if it passes, `build-image` builds and pushes the image. Tagging with the commit hash gives every artifact a unique name that traces back to the exact commit, making deployments and rollbacks precise (unlike a mutable `latest` tag).
</details>

### Exercise 3 — compute the metrics (medium)

In a quarter (65 working days) a team made 52 production deployments. 8 needed a rollback or hotfix; 5 deployments were unplanned fixes for incidents. The median time from commit to production was 30 hours. Give the deployment frequency, change fail rate, deployment rework rate and say which metric needs attention first, if the team's goal is releasing daily.

<details><summary>Solution</summary>

Deployment frequency: 52 / 65 = 0.8 per working day (about four per week, slightly under daily). Change fail rate: 8 / 52 = 15.4%. Deployment rework rate: 5 / 52 = 9.6%. Lead time 30 hours. Given the daily goal, both frequency and a 30-hour lead time point to pipeline or review delay, but the 15% fail rate suggests the quality gates are weak: speeding up without fixing that would make instability worse. Look at test coverage of the failing deployments and introduce canary checks, then reduce lead time.
</details>

### Exercise 4 — plan a schema change (medium)

You must rename the column `cust_name` to `customer_name` in a table used by a service deployed with rolling updates. Describe the steps so that no version of the code ever breaks.

<details><summary>Solution</summary>

Expand and contract. (1) Add `customer_name` (keep `cust_name`) and deploy code that writes to both and reads from the old one. (2) Backfill existing rows into `customer_name`. (3) Deploy code that reads from the new column (still writing both). (4) After all instances run it and you have confidence, deploy code that stops using `cust_name`. (5) In a later release drop `cust_name`. Each step is compatible with both the old and the new code running side by side during the rolling update, and each can be rolled back.
</details>

### Exercise 5 — choose the strategy (hard)

For each, choose rolling, blue-green, canary or feature flag (or a combination) and justify: (a) a stateless internal API with a mild impact if wrong; (b) a payment service where a bug costs real money and instant rollback is vital; (c) a new recommendation algorithm whose effect on users is uncertain; (d) a large UI redesign to be shown to staff first.

<details><summary>Solution</summary>

(a) **Rolling**: simple, no spare capacity, low risk. (b) **Blue-green** or canary with automatic rollback: instant switch back, or a tiny initial slice; combine with monitoring of error and decline rates. (c) **Canary or A/B test through a feature flag**: only real traffic shows the effect, and a measured subset limits harm; also compare business metrics. (d) **Feature flag** targeted at staff: the code is deployed everywhere but visible only to the chosen group; widen gradually.
</details>

### Exercise 6 — an MLOps pipeline (hard)

Sketch the stages and gates of a pipeline that retrains a churn model weekly and deploys it. Name three automated gates and what happens when each fails.

<details><summary>Solution</summary>

Stages: ingest new data, validate the data, build features, train, evaluate, register the model, deploy with shadow then canary, monitor. Gates: (1) **data validation** (schema, ranges, missing share, drift from the last training set): on failure the run stops, the previous model stays live and the data team is alerted. (2) **model quality gate** (beats the baseline and the production model on a fixed evaluation set, with fairness slices above a floor): on failure the new model is not registered as a candidate and the run is flagged. (3) **canary health gate** (live error rate, latency and prediction distribution compared with the production model): on failure traffic returns to the old model automatically. Each artifact (data version, code version, model) is recorded for reproducibility.
</details>

## Recap

- **CI** merges small changes often and tests every one; **continuous delivery** keeps every passing change releasable; **continuous deployment** releases it automatically.
- A **pipeline** is code: build, test, quality gates, package, deploy, monitor. **Build once, deploy the same artifact everywhere**, tagged with the commit.
- Keep **configuration and secrets outside the artifact**, and make staging resemble production.
- Reduce deployment risk with **rolling, blue-green and canary** strategies, **feature flags**, a tested **rollback** and **expand and contract** database changes.
- **IaC** and **containers** make environments reproducible and reviewable.
- **DORA** (2024 and 2025 reports): throughput (change lead time, deployment frequency, failed deployment recovery time) and instability (change fail rate, deployment rework rate); the older four keys were the previous framing. Use them as a team mirror, never as an individual scoreboard.
- **SLOs and error budgets** turn "speed versus stability" into a shared number; postmortems should be blameless.
- **MLOps** adds data validation, model gates, a registry, drift monitoring and retraining triggers to CI/CD.

## Go deeper

- [DORA — software delivery performance metrics](https://dora.dev/guides/dora-metrics/) — the current definitions of the five metrics and how to measure them.
- [GitHub Docs — Understanding GitHub Actions](https://docs.github.com/en/actions/get-started/understand-github-actions) — workflows, jobs, runners and triggers from the official documentation.
- [Martin Fowler — Continuous Integration](https://martinfowler.com/articles/continuousIntegration.html) — the classic article on the practice and its habits.
- [Martin Fowler — Blue Green Deployment](https://martinfowler.com/bliki/BlueGreenDeployment.html) — a short, clear explanation of the pattern and its database caveat.
- [Google SRE Book — Service Level Objectives](https://sre.google/sre-book/service-level-objectives/) — SLIs, SLOs and error budgets from the people who defined them.
- [The Twelve-Factor App](https://12factor.net/) — a concise method for building deployable services, including config, build/release/run and logs.
- [Google Cloud — MLOps: Continuous delivery and automation pipelines in machine learning](https://cloud.google.com/architecture/mlops-continuous-delivery-and-automation-pipelines-in-machine-learning) — maturity levels of automated ML pipelines.

**Next:** [lesson 10 — Clean code and design principles](10_clean_code_and_design_principles.md).
