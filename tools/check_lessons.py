#!/usr/bin/env python3
"""Check lessons against the lesson standard (quality gates).

    python tools/check_lessons.py                 # every lesson in every track
    python tools/check_lessons.py 01-python       # one track or folder
    python tools/check_lessons.py path/to/lesson.ipynb -v

Gates (thresholds depend on the lesson's profile, see PROFILES):
    words      explanation words (code, HTML comments excluded)
    code       code cells (notebooks) or fenced code blocks (Rust lessons)
    visuals    rendered images + mermaid diagrams (+ images in a companion *_lab.ipynb)
    exercises  "Exercise"/"Task" headings; solutions = <details><summary>Solution…
    links      external links in the "Go deeper" (or "More practice") section
    sections   required headings
    header     Level: Core|Stretch and an updated: YYYY-MM-DD date
    executed   every non-empty code cell has run (notebooks)
    internal   relative links point at files that exist
    listed     the lesson is linked from a README.md in its folder or a parent folder

A gate can be waived with an HTML comment in the lesson explaining why:
    <!-- waive: visuals — this lesson is a glossary -->
Exit code 1 if any lesson fails an unwaived gate.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from lessonlib import (  # noqa: E402
    EXERCISE_HEAD_RE,
    REPO,
    SOLUTION_RE,
    extract_links,
    find_lessons,
    has_heading,
    is_external,
    is_internal,
    load_lesson,
    rel,
    resolve_internal,
    section,
    strip_code,
)

CORE_SECTIONS = ("What you'll learn", "Big picture", "Common mistakes", "Interview corner", "Exercises", "Recap", "Go deeper")
LAB_SECTIONS = ("What you'll learn", "Exercises", "Recap", "Go deeper")

PROFILES: dict[str, dict] = {
    "core": {"words": 700, "code": 6, "visuals": 1, "exercises": 3, "links": 3, "sections": CORE_SECTIONS, "level": True},
    "stretch": {"words": 400, "code": 3, "visuals": 1, "exercises": 2, "links": 2, "sections": CORE_SECTIONS, "level": True},
    "lab": {"words": 400, "code": 3, "visuals": 1, "exercises": 2, "links": 2, "sections": LAB_SECTIONS, "level": True},
    "rust-core": {"words": 700, "code": 4, "visuals": 1, "exercises": 3, "links": 3, "sections": CORE_SECTIONS + ("From Python",), "level": True},
    "rust-stretch": {"words": 400, "code": 3, "visuals": 1, "exercises": 2, "links": 2, "sections": CORE_SECTIONS + ("From Python",), "level": True},
    "go-core": {"words": 700, "code": 4, "visuals": 1, "exercises": 3, "links": 3, "sections": CORE_SECTIONS + ("From Python and Rust",), "level": True},
    "go-stretch": {"words": 400, "code": 3, "visuals": 1, "exercises": 2, "links": 2, "sections": CORE_SECTIONS + ("From Python and Rust",), "level": True},
    "cloud-core": {"words": 1200, "code": 6, "visuals": 1, "exercises": 3, "links": 3, "sections": CORE_SECTIONS, "level": True},
    "cloud-stretch": {"words": 700, "code": 4, "visuals": 1, "exercises": 2, "links": 2, "sections": CORE_SECTIONS, "level": True},
    "assignment": {"words": 150, "code": 5, "visuals": 0, "exercises": 5, "links": 2, "sections": ("How this works", "More practice"), "level": False},
    "digest": {"words": 400, "code": 0, "visuals": 1, "exercises": 0, "links": 3, "sections": (), "level": False},
    "guide": {"words": 400, "code": 0, "visuals": 0, "exercises": 0, "links": 2, "sections": (), "level": False},
}


def profile_of(lesson) -> str:
    p = lesson.path
    if "11-interview-prep" in p.parts:
        return "guide"
    if p.parent.name == "10-frontier":
        return "digest"
    if re.match(r"^A\d+_", p.name):
        return "assignment"
    if p.stem.endswith("_lab"):
        return "lab"
    base = "stretch" if lesson.level == "Stretch" else "core"
    if "09-rust" in p.parts and p.suffix == ".md":
        return f"rust-{base}"
    if "13-go" in p.parts and p.suffix == ".md":
        return f"go-{base}"
    if "14-cloud-and-deployment" in p.parts:
        return f"cloud-{base}"
    return base


def listed_in_readme(path: Path, root: Path) -> bool:
    folder = path.parent
    root = root.resolve()
    while True:
        readme = folder / "README.md"
        if readme.exists() and readme.resolve() != path.resolve():
            for _label, target in extract_links(readme.read_text(encoding="utf-8")):
                if is_internal(target) and resolve_internal(readme, target, root) == path.resolve():
                    return True
        if folder.resolve() == root or folder.parent == folder:
            return False
        folder = folder.parent


def evaluate(path: Path, root: Path = REPO) -> tuple[str, dict, list[str], list[str]]:
    """Return (profile, metrics, failures, waived) for one lesson."""
    lesson = load_lesson(path)
    prof = profile_of(lesson)
    gate = dict(PROFILES[prof])
    if lesson.kind == "md" and prof in ("core", "stretch", "lab"):
        gate["code"] = 0  # concept lessons in markdown don't need code blocks
    md = lesson.markdown

    if lesson.kind == "ipynb":
        code = sum(1 for c in lesson.code_cells if c.strip())
    else:
        code = lesson.code_blocks
    visuals = lesson.image_outputs + lesson.md_images + lesson.mermaid
    lab = path.with_name(path.stem + "_lab.ipynb")
    if lesson.kind == "md" and lab.exists():
        visuals += load_lesson(lab).image_outputs
    exercises = len(EXERCISE_HEAD_RE.findall(strip_code(md)))
    solutions = len(SOLUTION_RE.findall(md))
    if prof.startswith("rust") and ("cargo test -p solutions" in md or "solutions/src" in md):
        solutions = max(solutions, exercises)
    if prof.startswith("go-") and "code/solutions/" in md:
        solutions = max(solutions, exercises)
    link_section = "More practice" if prof == "assignment" else "Go deeper"
    scope = md if prof in ("digest", "guide") else (section(md, link_section) or "")
    ext_links = {t for _l, t in extract_links(scope, include_images=False) if is_external(t)}
    missing = [s for s in gate["sections"] if not has_heading(md, s)]
    broken = [t for _l, t in extract_links(md) if is_internal(t) and not resolve_internal(path, t, root).exists()]

    metrics = {
        "words": lesson.words,
        "code": code,
        "visuals": visuals,
        "exercises": exercises,
        "solutions": solutions,
        "links": len(ext_links),
    }
    failures: list[str] = []
    for key in ("words", "code", "visuals", "exercises", "links"):
        if metrics[key] < gate[key]:
            failures.append(f"{key} {metrics[key]}<{gate[key]}")
    if exercises and solutions < min(exercises, max(gate["exercises"], 1)):
        failures.append(f"solutions {solutions}<{exercises}")
    if missing:
        failures.append("sections missing: " + ", ".join(missing))
    header_problems = []
    if gate["level"] and not lesson.level:
        header_problems.append("Level")
    if not lesson.updated:
        header_problems.append("updated date")
    if header_problems:
        failures.append("header missing: " + ", ".join(header_problems))
    if lesson.kind == "ipynb" and not lesson.executed:
        failures.append("executed: not all code cells have run")
    if broken:
        failures.append("internal links broken: " + ", ".join(sorted(set(broken))[:5]))
    if not listed_in_readme(path, root):
        failures.append("listed: not linked from any README.md")

    gate_of = {
        "words": "words", "code": "code", "visuals": "visuals", "exercises": "exercises", "links": "links",
        "solutions": "exercises", "sections": "sections", "header": "header", "executed": "executed",
        "internal": "internal", "listed": "listed",
    }
    waived = [f for f in failures if gate_of.get(f.split()[0].rstrip(":"), "") in lesson.waivers]
    failures = [f for f in failures if f not in waived]
    return prof, metrics, failures, waived


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("paths", nargs="*", help="lessons or folders (default: all tracks)")
    ap.add_argument("-v", "--verbose", action="store_true", help="show metrics for passing lessons too")
    args = ap.parse_args(argv)
    lessons = find_lessons(args.paths or None)
    if not lessons:
        print("no lessons found")
        return 0
    failed = 0
    for path in lessons:
        prof, m, failures, waived = evaluate(path)
        status = "FAIL" if failures else "PASS"
        failed += bool(failures)
        summary = f"words={m['words']} code={m['code']} visuals={m['visuals']} ex={m['exercises']}/{m['solutions']} links={m['links']}"
        if failures or args.verbose:
            print(f"{status}  {rel(path)}  [{prof}]  {summary}")
        else:
            print(f"{status}  {rel(path)}  [{prof}]")
        for f in failures:
            print(f"      ✗ {f}")
        for w in waived:
            print(f"      ~ waived: {w}")
    print(f"\n{len(lessons)} lessons: {len(lessons) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
