#!/usr/bin/env python3
"""Authoring helper for notebook lessons.

Notebooks are JSON, which is awkward to write by hand. Lessons can be drafted in the
plain-text "percent" format and converted:

    # %% [markdown]
    # # A heading
    # Some *markdown*.
    #
    # %%
    print("a code cell")

    # %% tags=["raises-exception"]
    1 / 0   # a cell that is *meant* to show an error (the runner allows it)

Commands:
    python tools/nbtool.py build lesson.py [-o lesson.ipynb]   percent text → notebook (no outputs)
    python tools/nbtool.py extract lesson.ipynb [-o lesson.py] notebook → percent text (outputs dropped)
    python tools/nbtool.py new 01-python/01-basics/06_loops.ipynb --title "Loops" --track "01 · Python › Basics"
                                                               new lesson from tools/templates/
"""

from __future__ import annotations

import argparse
import datetime as dt
import re
import sys
from pathlib import Path

import nbformat

TEMPLATES = Path(__file__).resolve().parent / "templates"
MARKER_RE = re.compile(r"^# %%(?:\s+(\[markdown\]))?.*$")
TAGS_RE = re.compile(r"tags=\[([^\]]*)\]")
KERNELSPEC = {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}


def percent_to_notebook(text: str) -> nbformat.NotebookNode:
    """Parse percent-format text into a notebook (cells only, no outputs)."""
    cells: list[tuple[str, list[str], list[str]]] = []
    kind, buf, tags = "code", [], []
    started = False
    for line in text.splitlines():
        m = MARKER_RE.match(line)
        if m:
            if started or any(s.strip() for s in buf):
                cells.append((kind, buf, tags))
            kind, buf, started = ("markdown" if m.group(1) else "code"), [], True
            found = TAGS_RE.search(line)
            tags = re.findall(r"[\w-]+", found.group(1)) if found else []
            continue
        buf.append(line)
    if started or any(s.strip() for s in buf):
        cells.append((kind, buf, tags))

    nb = nbformat.v4.new_notebook()
    nb.metadata["kernelspec"] = dict(KERNELSPEC)
    nb.metadata["language_info"] = {"name": "python"}
    for kind, lines, tags in cells:
        if kind == "markdown":
            md_lines = []
            for ln in lines:
                if ln.startswith("# "):
                    md_lines.append(ln[2:])
                elif ln.strip() == "#":
                    md_lines.append("")
                else:
                    md_lines.append(ln)
            src = "\n".join(md_lines).strip("\n")
            if src.strip():
                nb.cells.append(nbformat.v4.new_markdown_cell(src))
        else:
            src = "\n".join(lines).strip("\n")
            if src.strip():
                cell = nbformat.v4.new_code_cell(src)
                if tags:
                    cell.metadata["tags"] = tags
                nb.cells.append(cell)
    for i, cell in enumerate(nb.cells):  # stable ids keep diffs small
        cell["id"] = f"cell-{i:03d}"
    return nb


def notebook_to_percent(nb: nbformat.NotebookNode) -> str:
    """Render a notebook's cells as percent-format text (outputs are dropped)."""
    parts: list[str] = []
    for cell in nb.cells:
        src = cell.source if isinstance(cell.source, str) else "".join(cell.source)
        if cell.cell_type == "markdown":
            body = "\n".join(("# " + ln) if ln else "#" for ln in src.splitlines())
            parts.append("# %% [markdown]\n" + body)
        elif cell.cell_type == "code":
            tags = cell.get("metadata", {}).get("tags") or []
            marker = "# %%" + (" tags=[" + ", ".join(f'"{x}"' for x in tags) + "]" if tags else "")
            parts.append(marker + "\n" + src)
    return "\n\n".join(parts) + "\n"


def build(src: Path, out: Path | None) -> Path:
    out = out or src.with_suffix(".ipynb")
    nb = percent_to_notebook(src.read_text(encoding="utf-8"))
    nbformat.validate(nb)
    out.parent.mkdir(parents=True, exist_ok=True)
    nbformat.write(nb, out)
    return out


def extract(src: Path, out: Path | None) -> Path:
    out = out or src.with_suffix(".py")
    nb = nbformat.read(src, as_version=4)
    out.write_text(notebook_to_percent(nb), encoding="utf-8")
    return out


def new(path: Path, title: str, track: str, level: str, minutes: int, prereq: str) -> Path:
    today = dt.date.today().isoformat()
    fields = {"TITLE": title, "TRACK": track, "LEVEL": level, "MINUTES": str(minutes), "PREREQ": prereq, "DATE": today}
    template = TEMPLATES / ("lesson.md" if path.suffix == ".md" else "lesson_notebook.py")
    text = template.read_text(encoding="utf-8")
    for key, value in fields.items():
        text = text.replace("{{" + key + "}}", value)
    if path.exists():
        raise SystemExit(f"refusing to overwrite existing {path}")
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.suffix == ".md":
        path.write_text(text, encoding="utf-8")
    else:
        nb = percent_to_notebook(text)
        nbformat.validate(nb)
        nbformat.write(nb, path)
    return path


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("build", help="percent .py → .ipynb")
    b.add_argument("src", type=Path)
    b.add_argument("-o", "--out", type=Path)
    e = sub.add_parser("extract", help=".ipynb → percent .py")
    e.add_argument("src", type=Path)
    e.add_argument("-o", "--out", type=Path)
    n = sub.add_parser("new", help="create a lesson from the template")
    n.add_argument("path", type=Path)
    n.add_argument("--title", required=True)
    n.add_argument("--track", required=True, help='e.g. "01 · Python › Basics"')
    n.add_argument("--level", choices=["Core", "Stretch"], default="Core")
    n.add_argument("--minutes", type=int, default=45)
    n.add_argument("--prereq", default="none")
    args = ap.parse_args(argv)
    if args.cmd == "build":
        print(build(args.src, args.out))
    elif args.cmd == "extract":
        print(extract(args.src, args.out))
    else:
        print(new(args.path, args.title, args.track, args.level, args.minutes, args.prereq))
    return 0


if __name__ == "__main__":
    sys.exit(main())
