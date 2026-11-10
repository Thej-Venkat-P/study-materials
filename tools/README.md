# tools/

Helpers for reading, running and maintaining the lessons. Run everything from the repo root with the project's virtual environment (`.venv/bin/python …`, or activate it first).

## `studykit` — imported by lessons

Installed in editable mode by `requirements.txt` (`-e ./tools`), so `import studykit` works in every notebook.

| Module | What it gives you |
|---|---|
| `studykit.style` | `style.use()` — readable, colour-blind-safe plot defaults (white background, so plots also work in dark themes) |
| `studykit.viz` | Teaching diagrams: `flowchart`, `array_frames`, `table_match` (JOINs), `memory_diagram`, `gantt`, `heap_diagram`, `graph` |
| `studykit.sql` | `connect`, `run_sql` (returns a DataFrame), `run_script`, `tables`, `schema`, `check_query` (assignment checks) |
| `studykit.exercises` | `check(fn, cases)` and `check_value(x, expected)` — print ✓/✗ feedback and never raise, so "Run All" always finishes |
| `studykit.datasets` | `shop_db()` — the sample shop database (fresh in-memory SQLite) used by the databases track |

## Command-line tools

| Command | Purpose |
|---|---|
| `python tools/run_notebooks.py [paths…]` | Execute notebooks top to bottom and save outputs. FAIL on any error, SLOW if over `--budget` seconds (default 120). `--no-save` to only test. |
| `python tools/check_lessons.py [paths…] [-v]` | Quality gates from the lesson standard (words, code, visuals, exercises + solutions, links, sections, header, executed, internal links, listed in a README). |
| `python tools/check_links.py [paths…] [--online]` | Internal links (offline). `--online` also verifies external links: arXiv IDs against titles (flags a wrong paper), LeetCode slugs via its API, other URLs by HTTP. Results cached in `tools/.cache/` for 30 days (`--refresh` to ignore). Sites that block scripts can be listed, after checking by hand, in `tools/verified_links.txt` (reported as OK-MANUAL). |
| `python tools/check_solutions.py [paths…]` | Proves the hidden solutions are right: runs each notebook, swaps every exercise stub (or SQL `query`) for the solution in the following `<details>` block, and requires the checks to print ✓. |
| `python tools/check_rust.py` | Rust workspace in `09-rust/code`: rustfmt, clippy, build (incl. exercises), run every example, test the solutions. |
| `python tools/nbtool.py build x.py` | Turn a "percent format" draft (`# %%` / `# %% [markdown]` cells) into a notebook. `extract` does the reverse; `new` starts a lesson from a template. |

## Lesson profiles used by `check_lessons.py`

| Profile | Where | Main thresholds |
|---|---|---|
| core | any lesson with `Level: Core` | ≥ 700 words · ≥ 6 code cells (notebooks) · ≥ 1 visual · ≥ 3 exercises with solutions · ≥ 3 "Go deeper" links |
| stretch | `Level: Stretch` | ≥ 400 words · ≥ 3 code cells · ≥ 1 visual · ≥ 2 exercises · ≥ 2 links |
| lab | `*_lab.ipynb` companions | like stretch, lighter section list |
| rust-core / rust-stretch | `09-rust/**/NN_*.md` | like core/stretch, counts fenced code blocks, also needs a "From Python" section |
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
