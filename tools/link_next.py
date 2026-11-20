#!/usr/bin/env python3
"""Turn the plain-text "**Next:** …" line at the end of each lesson (notebook or markdown) into a link.

    python tools/link_next.py 01-python          # every section of a track, in order

Lessons are written one at a time, so when a lesson ships its successor usually doesn't exist
yet and the pointer is plain text. Run this when a section (or track) is complete: each lesson's
last "**Next:**" line becomes "**Next:** [lesson NN — Title](relative/path.ipynb)." pointing at
the lesson that follows it (also across sections). The last lesson of the track is left alone.
In notebooks only markdown cells are touched, so saved outputs stay valid. Labs, assignments and
track files (README, interview.md) are skipped. Safe to run repeatedly.
"""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path

import nbformat

sys.path.insert(0, str(Path(__file__).resolve().parent))
from lessonlib import is_companion_lab  # noqa: E402

LESSON_RE = re.compile(r"^(\d+)_.+\.(?:ipynb|md)$")
NEXT_RE = re.compile(r"^\*\*Next:\*\*.*$", re.M)


def lessons_in(track: Path) -> list[Path]:
    found = [
        p for p in track.rglob("*")
        if LESSON_RE.match(p.name) and ".ipynb_checkpoints" not in p.parts
        and not is_companion_lab(p) and "assignments" not in p.parts
    ]
    return sorted(found, key=lambda p: (p.parent.relative_to(track).as_posix(), int(LESSON_RE.match(p.name)[1])))


def markdown_parts(path: Path) -> list[str]:
    if path.suffix == ".md":
        return [path.read_text()]
    return [c.source for c in nbformat.read(path, as_version=4).cells if c.cell_type == "markdown"]


def title_of(path: Path) -> str:
    for source in markdown_parts(path):
        m = re.search(r"^# (.+)$", source, re.M)
        if m:
            heading = m.group(1).strip()
            if heading.lower().startswith(("project", "assignment")):
                return heading                      # "Project 01 — A command-line to-do app: …" stays whole
            return re.split(r"\s+[—–-]\s+", heading, maxsplit=1)[0]
    return path.stem


def link(track: Path) -> int:
    lessons = lessons_in(track)
    changed = 0
    for current, following in zip(lessons, lessons[1:]):
        target = os.path.relpath(following, current.parent).replace(os.sep, "/")
        number = LESSON_RE.match(following.name)[1]
        section = "" if following.parent == current.parent else f"{following.parent.name} · "
        title = title_of(following)
        label = title if title.lower().startswith(("project", "assignment")) else f"lesson {number} — {title}"
        line = f"**Next:** [{section}{label}]({target})."
        if current.suffix == ".md":
            text = current.read_text()
            matches = list(NEXT_RE.finditer(text))
            if not matches:
                print(f"  no **Next:** line in {current.relative_to(track)}")
            elif matches[-1].group(0) != line:
                last = matches[-1]
                current.write_text(text[: last.start()] + line + text[last.end():])
                changed += 1
            continue
        nb = nbformat.read(current, as_version=4)
        for cell in reversed(nb.cells):
            if cell.cell_type == "markdown" and NEXT_RE.search(cell.source):
                matches = list(NEXT_RE.finditer(cell.source))
                last = matches[-1]
                if last.group(0) != line:
                    cell.source = cell.source[: last.start()] + line + cell.source[last.end():]
                    nbformat.write(nb, current)
                    changed += 1
                break
        else:
            print(f"  no **Next:** line in {current.relative_to(track)}")
    return changed


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    track = Path(sys.argv[1]).resolve()
    print(f"{link(track)} lesson(s) updated in {track.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
