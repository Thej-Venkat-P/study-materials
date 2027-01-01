"""Tests for lesson discovery, link extraction and the quality gates."""

from pathlib import Path

import nbformat

import check_lessons
import lessonlib

MD = """# Heading

Text with a [link](https://example.com/a) and [internal](other.md).

```python
# not a heading
x = "[not a link](https://example.com/in-code)"
```

Inline `[code link](https://example.com/inline)` is ignored.

## Go deeper

- [One](https://one.example) — first
- [Two](https://two.example) — second

## Next
"""


def test_extract_links_skips_code():
    targets = [t for _l, t in lessonlib.extract_links(MD)]
    assert "https://example.com/a" in targets and "other.md" in targets
    assert all("in-code" not in t and "inline" not in t for t in targets)


def test_sections_and_headings_ignore_code_comments():
    assert lessonlib.has_heading(MD, "go deeper")
    assert not lessonlib.has_heading(MD, "not a heading")
    sec = lessonlib.section(MD, "Go deeper")
    assert "one.example" in sec and "Next" not in sec


def _good_notebook(path: Path) -> None:
    filler = " ".join(["word"] * 760)
    md = [
        "# Loops\n\nTrack › Basics · Level: Core · updated: 2026-11-10",
        "## What you'll learn\n- a\n- b\n- c",
        f"## Big picture\n{filler}",
        "## Common mistakes\n- x",
        "## Interview corner\n<details><summary>Answer</summary>yes</details>",
        "## Exercises\n### Exercise 1\n<details><summary>Solution</summary>a</details>\n"
        "### Exercise 2\n<details><summary>Solution</summary>b</details>\n"
        "### Exercise 3\n<details><summary>Solution</summary>c</details>",
        "## Recap\n- done",
        "## Go deeper\n- [A](https://a.example)\n- [B](https://b.example)\n- [C](https://c.example)",
    ]
    nb = nbformat.v4.new_notebook()
    nb.cells = [nbformat.v4.new_markdown_cell(m) for m in md]
    for i in range(6):
        cell = nbformat.v4.new_code_cell(f"print({i})")
        cell.execution_count = i + 1
        nb.cells.append(cell)
    plot = nbformat.v4.new_code_cell("plot()")
    plot.execution_count = 7
    plot.outputs = [nbformat.v4.new_output("display_data", data={"image/png": "iVBORw0KGgo=", "text/plain": "<Figure>"})]
    nb.cells.append(plot)
    nbformat.write(nb, path)


def test_good_lesson_passes_and_bad_lesson_fails(tmp_path):
    track = tmp_path / "01-python" / "01-basics"
    track.mkdir(parents=True)
    good, bad = track / "06_loops.ipynb", track / "07_lists.ipynb"
    _good_notebook(good)
    nbformat.write(nbformat.v4.new_notebook(cells=[nbformat.v4.new_markdown_cell("# Lists\nshort")]), bad)
    (tmp_path / "01-python" / "README.md").write_text("[Loops](01-basics/06_loops.ipynb)\n")

    assert lessonlib.find_lessons(None, root=tmp_path) == [good.resolve(), bad.resolve()]
    prof, metrics, failures, _ = check_lessons.evaluate(good, root=tmp_path)
    assert prof == "core" and failures == [], failures
    assert metrics["visuals"] == 1 and metrics["code"] == 7 and metrics["links"] == 3

    _, _, bad_failures, _ = check_lessons.evaluate(bad, root=tmp_path)
    joined = " | ".join(bad_failures)
    for gate in ("words", "code", "visuals", "exercises", "links", "sections missing", "header missing", "listed"):
        assert gate in joined, gate


def test_waiver_moves_failure_to_waived(tmp_path):
    folder = tmp_path / "02-core-cs" / "02-operating-systems"
    folder.mkdir(parents=True)
    lesson = folder / "01_what_an_os_does.md"
    lesson.write_text("# OS\nLevel: Core · updated: 2026-11-10\n<!-- waive: visuals — glossary -->\n")
    (folder / "README.md").write_text("[x](01_what_an_os_does.md)")
    _, _, failures, waived = check_lessons.evaluate(lesson, root=tmp_path)
    assert any(w.startswith("visuals") for w in waived)
    assert not any(f.startswith("visuals") for f in failures)


def _exercise_notebook(path: Path, solution_body: str) -> None:
    nb = nbformat.v4.new_notebook()
    nb.cells = [
        nbformat.v4.new_code_cell("from studykit.exercises import check"),
        nbformat.v4.new_code_cell("def double(x):\n    raise NotImplementedError\n\ncheck(double, [(2, 4), (5, 10)])"),
        nbformat.v4.new_markdown_cell(
            f"<details><summary>Solution</summary>\n\n```python\ndef double(x):\n    {solution_body}\n```\n</details>"
        ),
    ]
    nbformat.write(nb, path)


def test_check_solutions_accepts_right_and_rejects_wrong(tmp_path):
    import check_solutions

    good, bad = tmp_path / "good.ipynb", tmp_path / "bad.ipynb"
    _exercise_notebook(good, "return 2 * x")
    _exercise_notebook(bad, "return x + 1")
    assert [ok for _l, ok, _m in check_solutions.verify(good)] == [True]
    assert [ok for _l, ok, _m in check_solutions.verify(bad)] == [False]


def test_check_solutions_value_exercises(tmp_path):
    import check_solutions

    def notebook(path, solution):
        nb = nbformat.v4.new_notebook()
        nb.cells = [
            nbformat.v4.new_code_cell("from studykit.exercises import check_value"),
            nbformat.v4.new_code_cell("total = ...  # ← replace\ncheck_value(total, 6, name='total')"),
            nbformat.v4.new_markdown_cell(f"<details><summary>Solution</summary>\n\n```python\n{solution}\n```\n</details>"),
        ]
        nbformat.write(nb, path)

    good, bad = tmp_path / "good.ipynb", tmp_path / "bad.ipynb"
    notebook(good, "total = 1 + 2 + 3")
    notebook(bad, "total = 7")
    assert [ok for _l, ok, _m in check_solutions.verify(good)] == [True]
    assert [ok for _l, ok, _m in check_solutions.verify(bad)] == [False]


def test_check_solutions_list_placeholders(tmp_path):
    import check_solutions

    def notebook(path, solution):
        nb = nbformat.v4.new_notebook()
        nb.cells = [
            nbformat.v4.new_code_cell("from studykit.exercises import check_value"),
            nbformat.v4.new_code_cell("kinds = [..., ...]   # (a), (b)\ncheck_value(kinds, ['fit', 'overfit'], name='kinds')"),
            nbformat.v4.new_markdown_cell(f"<details><summary>Solution</summary>\n\n```python\n{solution}\n```\n</details>"),
        ]
        nbformat.write(nb, path)

    good, bad = tmp_path / "good.ipynb", tmp_path / "bad.ipynb"
    notebook(good, "kinds = ['fit', 'overfit']")
    notebook(bad, "kinds = ['fit', 'fit']")
    assert [ok for _l, ok, _m in check_solutions.verify(good)] == [True]
    assert [ok for _l, ok, _m in check_solutions.verify(bad)] == [False]


def test_check_solutions_class_exercises(tmp_path):
    import check_solutions

    def notebook(path, body):
        nb = nbformat.v4.new_notebook()
        nb.cells = [
            nbformat.v4.new_code_cell("from studykit.exercises import check"),
            nbformat.v4.new_markdown_cell("## Exercises"),
            nbformat.v4.new_code_cell(
                "class Box:\n    def __init__(self, side):\n        raise NotImplementedError\n\n"
                "    def volume(self):\n        raise NotImplementedError\n\n\n"
                "def volume_of(side):\n    return Box(side).volume()\n\n\ncheck(volume_of, [(2, 8)])"
            ),
            nbformat.v4.new_markdown_cell(
                "<details><summary>Solution</summary>\n\n```python\nclass Box:\n    def __init__(self, side):\n"
                f"        self.side = side\n\n    def volume(self):\n        return {body}\n```\n</details>"
            ),
        ]
        nbformat.write(nb, path)

    good, bad = tmp_path / "good.ipynb", tmp_path / "bad.ipynb"
    notebook(good, "self.side ** 3")
    notebook(bad, "self.side ** 2")
    assert [ok for _l, ok, _m in check_solutions.verify(good)] == [True]
    assert [ok for _l, ok, _m in check_solutions.verify(bad)] == [False]


def test_profiles_by_location(tmp_path):
    cases = {
        "07-gen-ai/10-frontier/deepseek.md": "digest",
        "02-core-cs/01-databases/assignments/A3_joins.ipynb": "assignment",
        "10-system-design/01-fundamentals/04_caching_lab.ipynb": "lab",
        "09-rust/01-basics/06_ownership.md": "rust-core",
        "11-interview-prep/01_roadmaps.md": "guide",
    }
    for relpath, expected in cases.items():
        p = tmp_path / relpath
        p.parent.mkdir(parents=True, exist_ok=True)
        if p.suffix == ".ipynb":
            nbformat.write(nbformat.v4.new_notebook(), p)
        else:
            p.write_text("# x\nLevel: Core\n")
        assert check_lessons.profile_of(lessonlib.load_lesson(p)) == expected, relpath


def test_links_with_parentheses_in_the_target():
    md = "See [Python](https://en.wikipedia.org/wiki/Python_(programming_language)). (Also [b](b.md).)"
    assert lessonlib.extract_links(md) == [
        ("Python", "https://en.wikipedia.org/wiki/Python_(programming_language)"),
        ("b", "b.md"),
    ]


def test_arxiv_lookup_retries_after_a_throttled_response(monkeypatch):
    import check_links

    atom = (
        '<feed xmlns="http://www.w3.org/2005/Atom"><entry>'
        "<id>http://arxiv.org/abs/1706.03762v7</id><title>Attention Is All You Need</title>"
        "</entry></feed>"
    )

    class Response:
        text = atom

        def __init__(self, status):
            self.status = status

        def raise_for_status(self):
            if self.status != 200:
                raise RuntimeError(f"HTTP {self.status}")

    replies = iter([Response(403), Response(200)])
    chk = check_links.Checker(refresh=True, max_age_days=30)
    monkeypatch.setattr(chk.session, "get", lambda *a, **k: next(replies))
    monkeypatch.setattr(check_links.time, "sleep", lambda s: None)
    chk.arxiv(["1706.03762"])
    assert chk.cache["arxiv:1706.03762"]["status"] == "OK"
    assert chk.cache["arxiv:1706.03762"]["detail"] == "Attention Is All You Need"


def test_check_solutions_runs_cells_without_its_own_future_imports():
    import check_solutions

    ns: dict = {}
    check_solutions.run("def f(x: int) -> int:\n    return x\nann = f.__annotations__['x']", ns)
    assert ns["ann"] is int  # a real type, as in the notebook — not the string 'int'


def test_runner_fails_on_an_error_raised_while_drawing_a_figure(tmp_path):
    import run_notebooks

    path = tmp_path / "draw_error.ipynb"
    nb = nbformat.v4.new_notebook()
    nb.cells = [  # the cell body runs; the bad mathtext only fails when the inline backend draws the figure
        nbformat.v4.new_code_cell("import matplotlib.pyplot as plt\nfig, ax = plt.subplots()\nax.set_title(r'$\\badcommand$')")
    ]
    nbformat.write(nb, path)
    status, _secs, detail = run_notebooks.run_one(path, cell_timeout=60, save=False)
    assert status == "FAIL" and "code cell 1" in detail and "ValueError" in detail


def test_unexpected_errors_ignores_cells_tagged_raises_exception():
    import run_notebooks

    cell = nbformat.v4.new_code_cell("1/0")
    cell.outputs = [nbformat.v4.new_output("error", ename="ZeroDivisionError", evalue="division by zero", traceback=[])]
    nb = nbformat.v4.new_notebook(cells=[cell])
    assert "ZeroDivisionError" in run_notebooks.unexpected_errors(nb)
    cell.metadata["tags"] = ["raises-exception"]
    assert run_notebooks.unexpected_errors(nb) == ""


def test_ship_flags_placeholder_prose_but_not_code(tmp_path):
    import ship

    nb = nbformat.v4.new_notebook()
    nb.cells = [nbformat.v4.new_markdown_cell("Results: TBD."), nbformat.v4.new_code_cell("# TBD in code is fine")]
    path = tmp_path / "x.ipynb"
    nbformat.write(nb, path)
    assert len(ship.placeholder_text(path)) == 1
    md = tmp_path / "y.md"
    md.write_text("# Title\nA lorem ipsum junk document and a tbd lowercase word are fine.\n")
    assert ship.placeholder_text(md) == []
    md.write_text("# Title\nPLACEHOLDERMAP\n`pm_PLACEHOLDER_TOKEN` is a fine example value.\n")
    assert len(ship.placeholder_text(md)) == 1


def test_link_cache_does_not_reuse_api_errors():
    import datetime as dt

    import check_links

    chk = check_links.Checker(refresh=False, max_age_days=30)
    now = dt.datetime.now().isoformat(timespec="seconds")
    chk.cache = {
        "arxiv:1706.03762": {"status": "UNVERIFIED", "detail": "arXiv API error: timeout", "checked": now},
        "arxiv:2010.11929": {"status": "OK", "detail": "An Image is Worth 16x16 Words", "checked": now},
        "url:https://blocked.example": {"status": "UNVERIFIED", "detail": "HTTP 403", "checked": now},
    }
    assert chk._fresh("arxiv:1706.03762") is None  # asked again on the next run
    assert chk._fresh("arxiv:2010.11929")["status"] == "OK"
    assert chk._fresh("url:https://blocked.example")["status"] == "UNVERIFIED"  # bot-blocked sites stay cached


def test_ship_flags_failed_self_checks_but_not_unattempted_ones(tmp_path):
    import ship

    nb = nbformat.v4.new_notebook()
    for text in ("✓ LC 1: all 4 checks passed.\n", "… two_sum: not attempted yet\n", "✗ LC 79: 4/5 checks passed.\n"):
        cell = nbformat.v4.new_code_cell("print('a ✗ in the source is fine')")
        cell.outputs = [nbformat.v4.new_output("stream", name="stdout", text=text)]
        nb.cells.append(cell)
    path = tmp_path / "01_x.ipynb"
    nbformat.write(nb, path)
    assert ship.failed_checks(path) == ["✗ LC 79: 4/5 checks passed."]
