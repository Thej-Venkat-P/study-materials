#!/usr/bin/env python3
"""Build and verify one lesson in a single step (the per-lesson routine).

    python tools/ship.py draft.py 01-python/01-basics/07_lists.ipynb   # notebook from a percent-format draft
    python tools/ship.py 01-python/01-basics/07_lists.ipynb            # notebook already in place
    python tools/ship.py 10-system-design/01-fundamentals/05_queues.md # markdown lesson
    python tools/ship.py 09-rust/01-basics/07_borrowing.md             # Rust lesson (also runs check_rust.py)
    python tools/ship.py 13-go/01-basics/04_arrays_slices_and_maps.md  # Go lesson (also runs check_go.py for its code)
    python tools/ship.py 14-cloud-and-deployment/02-containers/03_x.md # cloud lesson (also runs its commands; check_cloud.py)

Steps, stopping at the first one that fails:
  1. build      percent draft → notebook (only when a draft is given)
  2. run        execute top to bottom and save the outputs      (notebooks; run_notebooks.py)
                no self-check may print ✗ in the saved outputs
  3. solutions  every hidden solution must pass its check       (notebooks; check_solutions.py)
  4. rust       fmt, clippy, build, examples, solution tests    (lessons under 09-rust; check_rust.py)
     go         gofmt, vet, staticcheck, tests, example, and the code and output shown in the lesson (13-go; check_go.py)
     cloud      every command of the lesson, its output and its clean-up (14-cloud-and-deployment; check_cloud.py)
  5. privacy    no home directory or login name saved in the lesson
  6. readme     link the lesson in its track README and set its status to "ready"
  7. gates      the lesson standard                             (check_lessons.py -v)
  8. links      internal + online link check for this lesson    (check_links.py --online)
  9. sheet      all plots tiled into one image for a quick look (notebooks; tools/.cache/sheets/)

Use --offline to skip the online part of step 8. Safe to run for several lessons at the same
time: updates of shared files (READMEs, the link cache) are serialised with a file lock.
"""

from __future__ import annotations

import argparse
import base64
import io
import re
import subprocess
import sys
from pathlib import Path

import nbformat

TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parent
SHEETS = TOOLS / ".cache" / "sheets"
sys.path.insert(0, str(TOOLS))
from lessonlib import file_lock  # noqa: E402


def step(name: str, *cmd: str) -> bool:
    print(f"── {name}", flush=True)
    return subprocess.run([sys.executable, *cmd], cwd=ROOT).returncode == 0


def mark_ready(lesson: Path) -> str:
    """Link the lesson's row in the nearest track README and set its status to "ready".

    A companion lab (``NN_name_lab.ipynb``) is added to its lesson's row as "· [lab](…)". A lab that is a lesson
    of its own (its row's title ends in "lab", e.g. "Socket programming lab") is linked and marked ready like a lesson.
    """
    m = re.match(r"(\d+)_", lesson.name)
    if not m:
        return "skipped (file name has no NN_ prefix — list it in the README by hand)"
    number = m.group(1)
    is_lab = lesson.stem.endswith("_lab")
    for readme in (lesson.parent / "README.md", lesson.parent.parent / "README.md"):
        if not readme.exists():
            continue
        with file_lock(readme):
            same_dir = readme.parent == lesson.parent
            target = lesson.relative_to(readme.parent).as_posix()
            lines = readme.read_text().split("\n")
            in_section = same_dir
            for i, line in enumerate(lines):
                if line.startswith("#"):
                    in_section = same_dir or line.lstrip("# ").strip().split(" ")[0] == lesson.parent.name
                    continue
                if not in_section or not line.startswith(f"| {number} |"):
                    continue
                cells = line.split(" | ")
                title_text = re.sub(r"\]\(.*", "", cells[1].split(" · [lab](")[0]).lstrip("[").strip()
                is_lab = lesson.stem.endswith("_lab") and not title_text.lower().endswith(" lab")  # "Socket programming lab" is a lesson
                if f"]({target})" in line:
                    if is_lab or cells[-1].strip(" |") == "ready":
                        return f"already listed in {readme.relative_to(ROOT)}"
                elif is_lab:
                    cells[1] = f"{cells[1]} · [lab]({target})"
                    if "lab" not in cells[3]:
                        cells[3] = f"{cells[3]} + lab"
                    lines[i] = " | ".join(cells)
                    readme.write_text("\n".join(lines))
                    return f"lab linked in {readme.relative_to(ROOT)}"
                elif "](" in cells[1]:
                    title, sep, rest = cells[1].partition(" · [lab](")
                    if not sep or "](" in title:
                        continue  # row belongs to a different file with the same number
                    cells[1] = f"[{title}]({target}){sep}{rest}"  # lab was shipped first: link the title now
                else:
                    cells[1] = f"[{cells[1]}]({target})"
                if not is_lab:
                    cells[-1] = "ready |"
                lines[i] = " | ".join(cells)
                readme.write_text("\n".join(lines))
                return f"marked ready in {readme.relative_to(ROOT)}"
    return "NOT FOUND in a track README — add the row by hand"


def leaked_paths(lesson: Path) -> list[str]:
    """Local details that must never be saved in a lesson: the home directory or the login name
    (they appear when a cell prints an absolute path, sys.executable, or a library traceback)."""
    text = lesson.read_text(encoding="utf-8", errors="ignore")
    found = sorted(needle for needle in {str(Path.home()), Path.home().name} if needle and needle in text)
    if re.search(r"at 0x[0-9a-fA-F]{6,}", text):  # an object's memory address, e.g. <function f at 0x7f3a…>
        found.append("object address")
    return found


def silent_error_cells(lesson: Path) -> list[int]:
    """Code cells tagged "raises-exception" whose saved outputs contain no error — the demo
    that was meant to fail didn't (the text around it then describes an error nobody sees)."""
    nb = nbformat.read(lesson, as_version=4)
    bad, n = [], 0
    for cell in nb.cells:
        if cell.cell_type != "code":
            continue
        n += 1
        if "raises-exception" in cell.get("metadata", {}).get("tags", []):
            if not any(out.get("output_type") == "error" for out in cell.get("outputs", [])):
                bad.append(n)
    return bad


def failed_checks(lesson: Path) -> list[str]:
    """Self-check lines that failed ("✗ …") in the saved outputs. An unsolved exercise prints "…", so a
    "✗" means a worked example or its test case is wrong."""
    nb = nbformat.read(lesson, as_version=4)
    texts = [out.get("text", "") for cell in nb.cells if cell.cell_type == "code" for out in cell.get("outputs", [])]
    return [line for text in texts for line in text.splitlines() if line.startswith("✗")]


PLACEHOLDER = re.compile(r"\b(TBD|FIXME|PLACEHOLDER\w*)\b")  # case-sensitive: words a draft leaves for later


def placeholder_text(lesson: Path) -> list[str]:
    """Unfinished prose ("TBD", "FIXME") in a lesson's markdown, e.g. left by a fill script that stopped early."""
    if lesson.suffix == ".ipynb":
        prose = [c.source for c in nbformat.read(lesson, as_version=4).cells if c.cell_type == "markdown"]
    else:
        prose = [lesson.read_text(encoding="utf-8", errors="ignore")]
    return [m.group(0) for text in prose for m in re.finditer(r".{0,40}" + PLACEHOLDER.pattern + r".{0,40}", text)]


def contact_sheet(lesson: Path) -> str:
    """Tile every image output of the notebook into one PNG."""
    from PIL import Image

    nb = nbformat.read(lesson, as_version=4)
    images = []
    for cell in nb.cells:
        for out in cell.get("outputs", []):
            png = out.get("data", {}).get("image/png")
            if png:
                images.append(Image.open(io.BytesIO(base64.b64decode(png))).convert("RGB"))
    if not images:
        return "no image outputs"
    width = 620
    scaled = [im.resize((width, max(1, round(im.height * width / im.width)))) for im in images]
    columns = 2 if len(scaled) > 1 else 1
    rows = [scaled[i:i + columns] for i in range(0, len(scaled), columns)]
    heights = [max(im.height for im in row) for row in rows]
    sheet = Image.new("RGB", (columns * width, sum(heights)), "white")
    y = 0
    for row, h in zip(rows, heights):
        for c, im in enumerate(row):
            sheet.paste(im, (c * width, y))
        y += h
    SHEETS.mkdir(parents=True, exist_ok=True)
    track = lesson.relative_to(ROOT).parts[0]
    out = SHEETS / f"{track}__{lesson.parent.name}__{lesson.stem}.png"
    sheet.save(out)
    return f"{len(images)} plots → {out}"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("paths", nargs="+", help="[draft.py] lesson.ipynb | lesson.md")
    ap.add_argument("--offline", action="store_true", help="skip the online link check")
    args = ap.parse_args()
    if len(args.paths) == 2:
        draft, lesson = Path(args.paths[0]).resolve(), Path(args.paths[1]).resolve()
    elif len(args.paths) == 1:
        draft, lesson = None, Path(args.paths[0]).resolve()
    else:
        ap.error("give a lesson, or a draft and a notebook")
    rel = lesson.relative_to(ROOT).as_posix()
    notebook = lesson.suffix == ".ipynb"

    if draft is not None:
        lesson.parent.mkdir(parents=True, exist_ok=True)
        if not step("build", "tools/nbtool.py", "build", str(draft), "-o", rel):
            return 1
    if not lesson.exists():
        print(f"no such lesson: {rel}")
        return 1
    if notebook:
        if not step("run", "tools/run_notebooks.py", rel):
            return 1
        silent = silent_error_cells(lesson)
        if silent:
            print(f"── error cells\nFAIL  code cell(s) {silent} are tagged raises-exception but raised nothing — "
                  "fix the demo (or remove the tag).")
            return 1
        failed = failed_checks(lesson)
        if failed:
            print(f"── self-checks\nFAIL  {len(failed)} check(s) fail in the saved outputs, e.g. {failed[0]!r} — fix the example or its test case.")
            return 1
        if not step("solutions", "tools/check_solutions.py", rel):
            return 1
    if rel.startswith("09-rust/") and not step("rust", "tools/check_rust.py"):
        return 1
    if rel.startswith("14-cloud-and-deployment/") and not notebook and not step("cloud", "tools/check_cloud.py", rel):
        return 1
    if rel.startswith("13-go/") and not notebook and not step("go", "tools/check_go.py", rel):
        return 1
    unfinished = placeholder_text(lesson)
    if unfinished:
        print(f"── placeholders\nFAIL  unfinished text in the lesson: {unfinished[:3]}")
        return 1
    leaks = leaked_paths(lesson)
    if leaks:
        print(f"── privacy\nFAIL  the lesson contains a local path, login name or object address ({len(leaks)} kind(s)). "
              "Find the cell that prints an absolute path, sys.executable, a library traceback or an object repr like <… at 0x…> and change it.")
        return 1
    print("── readme\n" + mark_ready(lesson), flush=True)
    gates = step("gates", "tools/check_lessons.py", rel, "-v")
    links = step("links", "tools/check_links.py", rel, *([] if args.offline else ["--online"]))
    if notebook:
        print("── sheet\n" + contact_sheet(lesson))
    ok = gates and links
    print(f"\n{'SHIPPED' if ok else 'NEEDS WORK'}  {rel}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
