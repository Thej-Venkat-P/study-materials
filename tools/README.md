# tools/

Helpers for reading, running and maintaining the lessons. Run everything from the repo root with the project's virtual environment (`.venv/bin/python …`, or activate it first).

## `studykit` — imported by lessons

Installed in editable mode by `requirements.txt` (`-e ./tools`), so `import studykit` works in every notebook.

| Module | What it gives you |
|---|---|
| `studykit.style` | `style.use()` — readable, colour-blind-safe plot defaults (white background, so plots also work in dark themes) |
| `studykit.viz` | Teaching diagrams: `flowchart`, `array_frames`, `table_match` (JOINs), `memory_diagram`, `gantt`, `heap_diagram`, `graph`, `tree`, `dp_table`, `class_diagram` |
| `studykit.sql` | `connect`, `run_sql` (returns a DataFrame), `run_script`, `tables`, `schema`, `check_query` (checks a SELECT against an expected table), `check_statement` (runs an INSERT/UPDATE/DELETE/DDL answer, then checks a verification query) |
| `studykit.exercises` | `check(fn, cases)` and `check_value(x, expected)` — print ✓/✗ feedback and never raise, so "Run All" always finishes |
| `studykit.datasets` | `shop_db()` — the sample shop database (fresh in-memory SQLite) used by the databases track |

## Command-line tools

| Command | Purpose |
|---|---|
| `python tools/run_notebooks.py [paths…]` | Execute notebooks top to bottom and save outputs. FAIL on any error, SLOW if over `--budget` seconds (default 120). `--no-save` to only test. |
| `python tools/check_lessons.py [paths…] [-v]` | Quality gates from the lesson standard (words, code, visuals, exercises + solutions, links, sections, header, executed, internal links, listed in a README). |
| `python tools/check_links.py [paths…] [--online]` | Internal links (offline). `--online` also verifies external links: arXiv IDs against titles (flags a wrong paper), LeetCode slugs via its API, other URLs by HTTP. Results cached in `tools/.cache/` for 30 days (`--refresh` to ignore). Sites that block scripts can be listed, after checking by hand, in `tools/verified_links.txt` (reported as OK-MANUAL). |
| `python tools/check_solutions.py [paths…]` | Proves the hidden solutions are right: runs each notebook, swaps every exercise stub (a `raise NotImplementedError` function, a `name = ...` value checked by `check_value`, or a SQL `query`) for the solution in the following `<details>` block, and requires the checks to print ✓. |
| `python tools/ship.py [draft.py] lesson.ipynb` · `python tools/ship.py lesson.md` | The whole per-lesson routine in one step. Notebooks: build (from a percent draft), run, verify solutions, privacy scan, mark *ready* in the track README, quality gates, online link check, and a contact sheet of all plots in `tools/.cache/sheets/`. Markdown lessons: privacy, README, gates, links; lessons under `09-rust/` also run `check_rust.py`, lessons under `13-go/` run `check_go.py` for their own code, lessons under `14-cloud-and-deployment/` run `check_cloud.py`. `--offline` skips the online check. Several lessons can be shipped at once — shared files are updated under a lock. |
| `python tools/nbouts.py lesson.ipynb [skip]` | Prints the text outputs of the code cells, for proof-reading the prose against what the code really printed. |
| `python tools/link_next.py <track>` | Turns each lesson's closing `**Next:** …` line into a link to the lesson that follows it (across sections too). Run after finishing a section; safe to repeat. |
| `python tools/check_rust.py` | Rust workspace in `09-rust/code`: rustfmt, clippy, build (incl. exercises), run every example, test the solutions. |
| `python tools/check_go.py [lesson.md]` | Go module in `13-go/code`: gofmt, `go vet`, staticcheck, exercises compile, solutions and projects tested with the race detector, every example run. Compares each `go` and `text` block of the lessons with the real code and output. With a lesson, only that lesson and its folders. |
| `python tools/check_cloud.py [--static] [-v] [lesson.md]` | Cloud lessons: runs every `bash` block of the lesson in a copy of its lab, in a shell that can't reach a real account, compares the `text` blocks with the real output, and makes sure that nothing stays behind in Docker. Also shellcheck, actionlint, `tofu fmt`, pinned image versions, and a list of forbidden commands. `--static` needs no Docker, `-v` prints the output of each block. |
| `python tools/nbtool.py build x.py` | Turn a "percent format" draft (`# %%` / `# %% [markdown]` cells) into a notebook. `extract` does the reverse; `new` starts a lesson from a template. A code cell that is *meant* to show an error is marked `# %% tags=["raises-exception"]`. |

## Lesson profiles used by `check_lessons.py`

| Profile | Where | Main thresholds |
|---|---|---|
| core | any lesson with `Level: Core` | ≥ 700 words · ≥ 6 code cells (notebooks) · ≥ 1 visual · ≥ 3 exercises with solutions · ≥ 3 "Go deeper" links |
| stretch | `Level: Stretch` | ≥ 400 words · ≥ 3 code cells · ≥ 1 visual · ≥ 2 exercises · ≥ 2 links |
| lab | `*_lab.ipynb` companions | like stretch, lighter section list |
| rust-core / rust-stretch | `09-rust/**/NN_*.md` | like core/stretch, counts fenced code blocks, also needs a "From Python" section |
| go-core / go-stretch | `13-go/**/NN_*.md` | the same, needs a "From Python and Rust" section |
| cloud-core / cloud-stretch | `14-cloud-and-deployment/**/NN_*.md` | ≥ 1,200 / 700 words · ≥ 6 / 4 code blocks · the rest as in core/stretch |
| assignment | `A<N>_*.ipynb` | ≥ 5 tasks with solutions, "How this works" and "More practice" sections |
| digest | `07-gen-ai/10-frontier/*.md` | ≥ 400 words, ≥ 3 links, a date, ≥ 1 visual |
| guide | `11-interview-prep/*.md` | ≥ 400 words, ≥ 2 links |

Markdown concept lessons (not Rust) don't need code blocks. A gate can be waived with a reason: `<!-- waive: visuals — this lesson is a glossary -->`.

## Tests

```bash
.venv/bin/python -m pytest tools/tests -q
```

## Templates

`tools/templates/` holds starting points for each lesson type (notebook, markdown, Rust, assignment, case study, frontier entry, track README). `nbtool.py new` uses them.
