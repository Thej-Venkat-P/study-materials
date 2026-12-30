#!/usr/bin/env python3
"""Check the Go module in 13-go/code and the lessons that belong to it.

    python tools/check_go.py                                      # everything
    python tools/check_go.py 13-go/01-basics/04_arrays_slices_and_maps.md   # one lesson and its code

Every lesson has a code prefix: the letter of its section and its number, for example b04.
Its folders are examples/b04_*, exercises/b04_* and solutions/b04_* (projects: projects/p01_*).

Steps: gofmt → go vet and staticcheck (examples, solutions, projects) → exercises compile →
tests of solutions and projects with the race detector → exercises and solutions share the same
test files → every example runs → the lesson shows real code and real output:

    ```go          each part must appear in a .go file of the lesson (lines "// ..." skip code)
    ```text        each part must appear in the output of the example (lines "..." skip output)
    ```go sketch   not checked: code that doesn't compile on purpose, or is only an idea
    ```text sample not checked: output that changes from run to run (times, addresses)
    ```console     not checked: commands and what the Go tools answer

With one lesson, the tests of its exercises must also FAIL, because nobody has solved them yet.
Nothing is downloaded (GOPROXY=off). Exit code 1 if any step fails.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TRACK = ROOT / "13-go"
CODE = TRACK / "code"
LETTERS = {"01-basics": "b", "02-intermediate": "i", "03-advanced": "a", "04-projects": "p", "05-data-structures": "d"}
FENCE_RE = re.compile(r"^```(go|text)([^\n]*)\n(.*?)^```[ \t]*$", re.S | re.M)
SKIP_LINE_RE = re.compile(r"^(?://\s*)?(?:\.\.\.|…)$")
UNCHECKED = {"go": "sketch", "text": "sample"}
RUN_SECONDS = 60


def tool(name: str) -> str | None:
    """Path of a Go tool: on PATH, in ~/.local/go/bin or in ~/go/bin."""
    places = [shutil.which(name), Path.home() / ".local" / "go" / "bin" / name, Path.home() / "go" / "bin" / name]
    return next((str(p) for p in places if p and Path(p).exists()), None)


def environment() -> dict[str, str]:
    env = dict(os.environ, GOTOOLCHAIN="local", GOPROXY="off", GOFLAGS="-mod=readonly")
    env["PATH"] = os.pathsep.join([env.get("PATH", ""), str(Path.home() / ".local" / "go" / "bin")])
    return env


def execute(cmd: list[str], cwd: Path = CODE, timeout: int = 600) -> tuple[bool, str]:
    try:
        proc = subprocess.run(cmd, cwd=cwd, env=environment(), capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return False, f"no end after {timeout} s"
    return proc.returncode == 0, proc.stdout + proc.stderr


def report(step: str, ok: bool, details: str = "") -> bool:
    print(f"{'PASS' if ok else 'FAIL'}  {step}", flush=True)
    if not ok and details.strip():
        print("\n".join("      " + line for line in details.strip().splitlines()[-30:]))
    return ok


# ---------------------------------------------------------------- lesson text against code and output

def normal(text: str) -> list[str]:
    """Lines without indentation, repeated spaces and blank lines (gofmt aligns comments differently in excerpts)."""
    return [" ".join(line.split()) for line in text.splitlines() if line.strip()]


def parts(block: str) -> list[list[str]]:
    """The block cut at lines that only say "..." (or "// ...")."""
    out: list[list[str]] = [[]]
    for line in normal(block):
        if SKIP_LINE_RE.match(line):
            out.append([])
        else:
            out[-1].append(line)
    return [p for p in out if p]


def contains(haystack: list[str], needle: list[str]) -> bool:
    n = len(needle)
    return any(haystack[i:i + n] == needle for i in range(len(haystack) - n + 1))


def unverified_blocks(lesson: str, sources: list[str], output: str) -> list[str]:
    """Descriptions of ```go and ```text blocks that don't match the code or the output."""
    code, printed = [normal(s) for s in sources], normal(output)
    problems = []
    for m in FENCE_RE.finditer(lesson):
        language, info, block = m[1], m[2].strip(), m[3]
        line = lesson.count("\n", 0, m.start()) + 1
        if info == UNCHECKED[language]:
            continue
        if info:
            problems.append(f"line {line}: ```{language} {info}: the only word allowed here is {UNCHECKED[language]!r}")
            continue
        for part in parts(block):
            found = any(contains(c, part) for c in code) if language == "go" else contains(printed, part)
            if not found:
                where = "a .go file of this lesson" if language == "go" else "the output of the example"
                problems.append(f"line {line}: ```{language} block not found in {where}: {part[0][:90]}")
    return problems


# ---------------------------------------------------------------- the module

def prefix_of(lesson: Path) -> str:
    """b04 for 13-go/01-basics/04_topic.md."""
    return LETTERS[lesson.parent.name] + lesson.name[:2]


def folders(kind: str, prefix: str = "") -> list[Path]:
    base = CODE / kind
    return sorted(p for p in base.glob(f"{prefix}*") if p.is_dir() and any(p.rglob("*.go"))) if base.exists() else []


def lessons() -> list[Path]:
    return sorted(p for s in LETTERS for p in (TRACK / s).glob("[0-9][0-9]_*.md"))


def go_files(prefix: str) -> list[str]:
    found = [f for kind in ("examples", "solutions", "exercises", "projects") for d in folders(kind, prefix + "_") for f in d.rglob("*.go")]
    return [f.read_text(encoding="utf-8") for f in found]


def different_tests(prefix: str = "") -> list[str]:
    """Exercise folders whose test files aren't the same as those of the solutions."""
    bad = []
    for ex in folders("exercises", prefix):
        mine = {p.name: p.read_bytes() for p in ex.glob("*_test.go")}
        theirs = {p.name: p.read_bytes() for p in (CODE / "solutions" / ex.name).glob("*_test.go")}
        if not mine or mine != theirs:
            bad.append(f"exercises/{ex.name}: test files differ from solutions/{ex.name} (or there are none)")
    return bad


def solved_tests(go: str, folder: Path) -> list[str]:
    """Top-level tests of an exercise folder that pass although nobody has solved the exercise."""
    _ok, out = execute([go, "test", "-json", f"./exercises/{folder.name}"])
    passed = []
    for line in out.splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        name = event.get("Test", "")
        if event.get("Action") == "pass" and name.startswith("Test") and "/" not in name:
            passed.append(f"exercises/{folder.name}: {name} passes without a solution")
    return passed


def main(argv: list[str]) -> int:
    go, gofmt, staticcheck = tool("go"), tool("gofmt"), tool("staticcheck")
    if not go or not gofmt:
        raise SystemExit("go not found — see README.md → Setup")
    if not (CODE / "go.mod").exists():
        print(f"no Go module at {CODE}")
        return 1

    single = [Path(a).resolve() for a in argv]
    chosen = single or lessons()
    prefixes = [prefix_of(p) + "_" for p in single] or [""]
    of = {k: [d for p in prefixes for d in folders(k, p)] for k in ("examples", "exercises", "solutions", "projects")}
    pattern = {k: [f"./{k}/{d.name}/..." for d in ds] for k, ds in of.items()} if single else {k: [f"./{k}/..."] if ds else [] for k, ds in of.items()}
    checked = pattern["examples"] + pattern["solutions"] + pattern["projects"]
    results: list[bool] = []

    if single:
        for lesson in single:
            prefix = prefix_of(lesson)
            kinds = ("projects",) if prefix[0] == "p" else ("examples", "exercises", "solutions")
            missing = [f"{k}/{prefix}_*" for k in kinds if len(folders(k, prefix + "_")) != 1]
            results.append(report(f"code folders of {prefix}", not missing, "expected exactly one folder: " + ", ".join(missing)))
        if not all(results):
            return 1

    where = [str(d) for ds in of.values() for d in ds]
    _ok, unformatted = execute([gofmt, "-l", *where]) if where else (True, "")
    results.append(report("gofmt", not unformatted.strip(), "not formatted:\n" + unformatted.replace(str(CODE) + "/", "")))
    if checked:
        results.append(report("go vet (examples, solutions, projects)", *execute([go, "vet", *checked])))
        if staticcheck:
            results.append(report("staticcheck", *execute([staticcheck, *checked])))
        else:
            print("skip  staticcheck (not installed)")
    if pattern["exercises"]:
        results.append(report("exercises compile", *execute([go, "test", "-run", "^$", *pattern["exercises"]])))
    differing = [b for p in prefixes for b in different_tests(p)]
    results.append(report("exercises and solutions have the same tests", not differing, "\n".join(differing)))
    tested = pattern["solutions"] + pattern["projects"]
    if tested:
        results.append(report("go test -race (solutions, projects)", *execute([go, "test", "-race", *tested])))
    if single and of["exercises"]:
        solved = [s for d in of["exercises"] for s in solved_tests(go, d)]
        results.append(report("tests of the exercises fail until they are solved", not solved, "\n".join(solved)))

    outputs: dict[str, str] = {}
    if of["examples"]:
        with tempfile.TemporaryDirectory(prefix="check_go_") as tmp:
            built = report("build examples", *execute([go, "build", "-o", tmp + "/", *pattern["examples"]]))
            results.append(built)

            def one(folder: Path) -> tuple[str, bool, str]:
                program = Path(tmp) / folder.name
                if not program.exists():
                    return folder.name, False, "no program was built (package main missing?)"
                ok, out = execute([str(program)], cwd=folder, timeout=RUN_SECONDS)
                return folder.name, ok, out

            if built:
                with ThreadPoolExecutor(max_workers=4) as pool:
                    for name, ok, out in pool.map(one, of["examples"]):
                        outputs[name.split("_")[0]] = out
                        results.append(report(f"run example {name}", ok, out))

    for lesson in chosen:
        if not lesson.exists():
            results.append(report(f"lesson {lesson.name}", False, "no such file"))
            continue
        prefix = prefix_of(lesson)
        problems = unverified_blocks(lesson.read_text(encoding="utf-8"), go_files(prefix), outputs.get(prefix, ""))
        results.append(report(f"code and output shown in {lesson.parent.name}/{lesson.name}", not problems, "\n".join(problems)))

    failed = results.count(False)
    print(f"\n{len(results)} steps: {len(results) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
