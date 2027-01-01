# Study materials — learn CS, data science, ML, Gen AI, Rust, Go and security from scratch

A self-contained course for revising and learning from the ground up: Python, core computer science, math, data science, machine learning, deep learning, generative AI (including a dated log of frontier papers), data structures and algorithms with LeetCode practice, Rust, Go, system design, cybersecurity, and interview preparation. Every lesson explains before it shows, uses examples and visualizations, ends with exercises, and links to primary sources for depth.

> **New here?** Choose a [study path](#study-paths), copy the [progress tracker](11-interview-prep/07_progress_tracker_template.md), and start with the first track of your path. An interview date is already fixed? Then begin with the [roadmaps](11-interview-prep/01_roadmaps.md).

## Tracks

| # | Track | What you'll learn | Status |
|---|---|---|---|
| 01 | [Python](01-python/README.md) | Basics → advanced (generators, decorators, concurrency) → Python's data structures (heapq, bisect, sortedcontainers) | **ready** (50 lessons + 3 projects) |
| 02 | [Core CS](02-core-cs/README.md) | [Databases](02-core-cs/01-databases/README.md) (SQL, NoSQL, normalization, assignments) · [Operating systems](02-core-cs/02-operating-systems/README.md) · [Networking](02-core-cs/03-networking/README.md) · [Software engineering & project management](02-core-cs/04-software-engineering/README.md) | **ready** — databases (17 lessons + 10 assignments), operating systems, networking, software engineering (10 lessons each) |
| 03 | [Math for data science](03-math/README.md) | From basic calculus: gradients, linear algebra, probability, statistics, A/B testing, information theory | **ready** (29 lessons + interview bank) |
| 04 | [Data science](04-data-science/README.md) | NumPy, pandas, data collection, cleaning, EDA, visualization, feature engineering | **ready** (16 lessons + interview bank) |
| 05 | [Machine learning](05-machine-learning/README.md) | Models from scratch and with scikit-learn, evaluation, tuning, MLOps, ML system design | **ready** (29 lessons + interview bank) |
| 06 | [Deep learning](06-deep-learning/README.md) | Backprop from scratch, PyTorch, CNNs, RNNs, attention, transformers, VAEs, GANs | **ready** (19 lessons + interview bank) |
| 07 | [Generative AI](07-gen-ai/README.md) | LLMs, BERT/GPT/MoE, training and alignment, inference, RAG, agents, image generation, multimodal, dated frontier log | **ready** (55 lessons + interview bank + 9 frontier digests) |
| 08 | [Data structures & algorithms](08-dsa/README.md) | Patterns with visual walkthroughs and Python templates, 296 tracked LeetCode problems (NeetCode 150, Blind 75, Grind 75), the same patterns in Rust and Go | **ready** (25 lessons + interview bank + problem tracker) |
| 09 | [Rust](09-rust/README.md) | Rust from scratch for Python developers, with side-by-side translations | **ready** (43 lessons + 3 projects) |
| 10 | [System design](10-system-design/README.md) | A method for every design question, building blocks with labs, 22 case studies, low-level design with tested code, 39 assignments with rubrics | **ready** (21 lessons + 22 case studies + 8 low-level design lessons + interview bank) |
| 11 | [Interview prep](11-interview-prep/README.md) | Roadmaps for three roles, behavioural stories, ML case interviews, take-home assignments, 20 timed mock sets, CV and portfolio, progress tracker, index of all 823 bank questions | **ready** (8 guides + interview bank) |
| 12 | [Cybersecurity](12-cybersecurity/README.md) | Protecting yourself, your systems and your code: cryptography, web, hardening, detection, legal hacking practice, AI security, with optional Docker labs | **ready** (34 lessons + practice roadmap + interview bank) |
| 13 | [Go](13-go/README.md) | Go for people who know some Python and Rust: slices, interfaces, goroutines, services, performance, data structures for DSA; three languages side by side | **ready** (38 lessons + 3 projects + interview bank) |

## Study paths

- **A. Data science → ML → Gen AI:** 01 Python (basics, intermediate) → 03 Math → 04 Data science → 05 ML → 06 DL → 07 Gen AI. When you start to apply: 11 Interview prep.
- **B. Interviews (CS side):** 01 Python (incl. data structures) → 08 DSA → 02 Core CS (databases first) → 10 System design → 11 Interview prep.
- **C. Rust and Go:** after 01 Python basics → 09 Rust → 13 Go. Go needs only the basics section of Rust.
- **D. Security:** 01 Python basics → 02 Core CS (operating systems, networking) → 12 Cybersecurity. Its AI section also needs 07 Gen AI.

Paths A and B work well in parallel (for example, A on weekdays and B on weekends).

## How lessons work

Every lesson follows the same shape:

1. **What you'll learn** — the outcomes, up front.
2. **Big picture** — the intuition in plain English, with an analogy.
3. **Concepts** — explanation → small example → "what just happened".
4. **Visualize it** — plots and diagrams.
5. **Common mistakes** and an **Interview corner** (questions with collapsible answers).
6. **Exercises** — easy → hard. Write your code where it says `your code here`; the check prints ✓ or ✗ and never stops "Run All". Solutions are in collapsible **Solution** blocks — try first.
7. **Recap** and **Go deeper** — curated links (docs, papers, courses) for more detail.

Other conventions:

- **Level:** *Core* lessons are enough for interviews; *Stretch* lessons add depth.
- **Formats:** code-heavy lessons are Jupyter notebooks saved *with* their outputs, so you can read them (plots included) before running anything. Concept-heavy lessons (OS, networking, system design, paper digests) are markdown with diagrams, plus a notebook lab when a simulation helps. Rust and Go lessons are markdown plus a project with code that you run and test.
- **Dates:** every lesson shows when it was last updated; fast-moving topics (models, tools, benchmarks) say "as of" a date.
- **Your own notes and experiments:** name them `something.private.md` or copy a notebook to `06_loops.private.ipynb`. Files with `.private.` in the name are never committed and never overwritten by the tools.

## Setup

**Python** (3.12 or newer; tested on 3.14):

```bash
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -m pip install torch --index-url https://download.pytorch.org/whl/cpu   # CPU-only PyTorch
```

On Ubuntu/Debian, if `python3 -m venv` says *ensurepip is not available*, either install it (`sudo apt install python3-venv`) or bootstrap pip without sudo:

```bash
python3 -m venv --without-pip .venv
python3 -m pip --python .venv/bin/python install pip
```

**Opening notebooks:** in VS Code, open a `.ipynb` file → *Select Kernel* → *Python Environments* → `.venv`. Or run `.venv/bin/jupyter lab`.

**Rust** (for track 09):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cd 09-rust/code && cargo run -p examples --bin 01_why_rust_and_setup
```

**Go** (for track 13): install Go 1.27 from [go.dev/dl](https://go.dev/dl/), then

```bash
cd 13-go/code && go run ./examples/b01...
```

**Recommended VS Code extensions:** Python, Jupyter, [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer), [Go](https://marketplace.visualstudio.com/items?itemName=golang.go), and [Markdown Preview Mermaid Support](https://marketplace.visualstudio.com/items?itemName=bierner.markdown-mermaid) (renders the diagrams in markdown previews; GitHub renders them natively).

**Optional — Docker** (Postgres for SQL practice, plus JupyterLab): `docker compose up --build`. Details in [`docker/README.md`](docker/README.md).

## Checking and adding lessons

The [`tools/`](tools/README.md) folder has the helpers lessons import (`studykit`) and the checks:

```bash
.venv/bin/python tools/run_notebooks.py 01-python      # run notebooks, save outputs
.venv/bin/python tools/check_lessons.py 01-python      # quality gates
.venv/bin/python tools/check_links.py --online         # verify links (arXiv titles, LeetCode slugs, URLs)
.venv/bin/python tools/check_rust.py                   # Rust workspace
.venv/bin/python tools/check_go.py                     # Go module
```

## Licence

[MIT](LICENSE): you may use, change and share this material, also commercially, as long as the licence text stays with it. Linked books, papers, videos and LeetCode problems belong to their owners.
