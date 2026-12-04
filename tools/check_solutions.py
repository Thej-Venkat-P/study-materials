#!/usr/bin/env python3
"""Verify that the hidden solutions in notebook lessons actually pass their exercise checks.

    python tools/check_solutions.py 01-python/01-basics/06_loops.ipynb
    python tools/check_solutions.py 01-python            # every notebook in a folder

How it works, per notebook:
  1. Run the code cells in order (plots disabled), like "Run All".
  2. For each exercise cell — a code cell containing ``raise NotImplementedError`` (function
     exercises), ``name = ...`` or ``name = [..., ...]`` placeholders checked by ``check_value``
     (value exercises) or a
     ``query = \"\"\"…\"\"\"`` string (SQL tasks) — take the solution from the next markdown
     cell's ``<details><summary>Solution…`` block (```python or ```sql fence).
  3. Python: re-run the exercise cell with the solution in place of its stub functions, stub
     classes (a class with a stub method) and ``... `` placeholders — as a learner would edit it.
     SQL: re-run the exercise cell with ``query`` replaced by the solution SQL.
  4. The re-run must print at least one ✓ and no ✗ / "not attempted".
Cells before a lesson's "## Exercises" heading are never treated as Python exercises.
Exit code 1 if any solution fails.
"""

from __future__ import annotations

import ast
import contextlib
import io
import os
import re
import sys
from pathlib import Path

import nbformat

sys.path.insert(0, str(Path(__file__).resolve().parent))
from lessonlib import rel  # noqa: E402

SOLUTION_BLOCK = re.compile(r"<details>\s*<summary>[^<]*solution[^<]*</summary>(.*?)</details>", re.S | re.I)
FENCE = re.compile(r"```(python|sql)\s*\n(.*?)```", re.S)


def solution_code(markdown: str) -> tuple[str, str] | None:
    m = SOLUTION_BLOCK.search(markdown)
    if not m:
        return None
    f = FENCE.search(m.group(1))
    return (f.group(1), f.group(2)) if f else None


def is_stub(fn: ast.FunctionDef) -> bool:
    return any(
        isinstance(node, ast.Raise) and "NotImplementedError" in ast.unparse(node)
        for node in ast.walk(fn)
    )


def has_ellipsis(node: ast.expr | None) -> bool:
    """``...`` itself, or anywhere inside a list/tuple/set/dict literal (studykit's "not attempted")."""
    if isinstance(node, ast.Constant):
        return node.value is ...
    if isinstance(node, (ast.List, ast.Tuple, ast.Set)):
        return any(has_ellipsis(e) for e in node.elts)
    if isinstance(node, ast.Dict):
        return any(has_ellipsis(n) for n in [*node.keys, *node.values])
    return False


def is_placeholder(node: ast.stmt) -> bool:
    """``name = ...`` or ``name = [..., ...]`` — the slot a learner fills in for a value exercise."""
    return isinstance(node, ast.Assign) and has_ellipsis(node.value)


def is_stub_class(node: ast.stmt) -> bool:
    """A class the learner must complete: at least one of its methods is still a stub."""
    return isinstance(node, ast.ClassDef) and any(
        isinstance(item, ast.FunctionDef) and is_stub(item) for item in node.body
    )


def without_stubs(src: str) -> str:
    tree = ast.parse(src)
    tree.body = [
        n for n in tree.body
        if not (isinstance(n, ast.FunctionDef) and is_stub(n)) and not is_placeholder(n) and not is_stub_class(n)
    ]
    return ast.unparse(tree)


def with_solution(src: str, solution: str) -> str:
    """The exercise cell as a learner would leave it: the solution code takes the place of the
    stubs (it is inserted where the first stub stood), everything else stays in order."""
    tree, answer = ast.parse(src), ast.parse(solution)

    def is_slot(node: ast.stmt) -> bool:
        return (isinstance(node, ast.FunctionDef) and is_stub(node)) or is_placeholder(node) or is_stub_class(node)

    first = next((i for i, node in enumerate(tree.body) if is_slot(node)), 0)
    tree.body = tree.body[:first] + answer.body + [n for n in tree.body[first:] if not is_slot(n)]
    return ast.unparse(tree)


def with_query(src: str, sql: str) -> str:
    tree = ast.parse(src)
    for node in tree.body:
        if isinstance(node, ast.Assign) and any(getattr(t, "id", None) == "query" for t in node.targets):
            node.value = ast.Constant(sql)
    return ast.unparse(tree)


def run(src: str, ns: dict) -> str:
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        # dont_inherit: this module's `from __future__ import annotations` must not leak into lesson
        # code (it would turn annotations into strings, unlike in the notebook)
        exec(compile(src, "<cell>", "exec", dont_inherit=True), ns)  # noqa: S102 - executing our own lesson code
    return buf.getvalue()


def verify(path: Path) -> list[tuple[str, bool, str]]:
    import warnings

    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    warnings.filterwarnings("ignore", message=".*non-interactive.*cannot be shown")

    nb = nbformat.read(path, as_version=4)
    cwd = os.getcwd()
    os.chdir(path.parent)
    ns: dict = {"__name__": "__main__", "display": lambda *a, **k: None}
    results: list[tuple[str, bool, str]] = []
    try:
        cells = nb.cells
        # Python exercises live after the "## Exercises" heading (when a lesson has one); cells
        # before it that merely demonstrate the exercise format are not exercises.
        first_ex = next(
            (k for k, c in enumerate(cells) if c.cell_type == "markdown" and re.search(r"^## Exercises", c.source, re.M)),
            -1,
        )
        for i, cell in enumerate(cells):
            if cell.cell_type != "code":
                continue
            src = cell.source
            if "raises-exception" in cell.get("metadata", {}).get("tags", []):
                with contextlib.suppress(Exception):  # a cell that demonstrates an error on purpose
                    run(src, ns)
                continue
            run(src, ns)
            plt.close("all")
            is_value_ex = "check_value(" in src and any(is_placeholder(n) for n in ast.parse(src).body)
            is_python_ex = ("raise NotImplementedError" in src or is_value_ex) and i > first_ex
            is_sql_ex = re.search(r"^query\s*=", src, re.M) is not None and ("check_query" in src or "check_statement" in src)
            if not (is_python_ex or is_sql_ex):
                continue
            nxt = next((c for c in cells[i + 1:] if c.cell_type == "markdown"), None)
            sol = solution_code(nxt.source) if nxt else None
            label = f"cell {i}"
            if not sol:
                results.append((label, False, "no ```python/```sql solution found in the next markdown cell"))
                continue
            lang, code = sol
            try:
                if lang == "python":
                    out = run(with_solution(src, code), ns)
                else:
                    out = run(with_query(src, code), ns)
            except Exception as exc:  # noqa: BLE001
                results.append((label, False, f"solution raised {type(exc).__name__}: {exc}"))
                continue
            ok = "✓" in out and "✗" not in out and "not attempted" not in out
            results.append((label, ok, out.strip().splitlines()[0] if out.strip() else "(no output)"))
    finally:
        os.chdir(cwd)
    return results


def main(argv: list[str] | None = None) -> int:
    args = sys.argv[1:] if argv is None else argv
    if not args:
        print(__doc__)
        return 2
    notebooks: list[Path] = []
    for a in args:
        p = Path(a).resolve()
        notebooks += sorted(p.rglob("*.ipynb")) if p.is_dir() else [p]
    notebooks = [p for p in notebooks if ".private." not in p.name and ".ipynb_checkpoints" not in p.parts]
    failed = 0
    for nb_path in notebooks:
        results = verify(nb_path)
        if not results:
            continue
        bad = [r for r in results if not r[1]]
        failed += len(bad)
        print(f"{'PASS' if not bad else 'FAIL'}  {rel(nb_path)}  ({len(results) - len(bad)}/{len(results)} solutions verified)")
        for label, ok, msg in results:
            if not ok:
                print(f"      ✗ {label}: {msg}")
    print(f"\n{failed} failing solution(s)")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
