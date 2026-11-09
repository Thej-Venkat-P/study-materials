#!/usr/bin/env python3
"""kb_id: meta-test-run-py | version: 1.0 | status: active | added: 2026-07-19

Run every lesson *.py under the repo (skips library/template modules by default).

Usage (from repo root):
  .venv/bin/python _meta/run_all_python_lessons.py
  .venv/bin/python _meta/run_all_python_lessons.py --include-libs
"""

from __future__ import annotations

import argparse
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SKIP_DEFAULT = {
    "sql_sandbox.py",
    "lesson_py_stub.py",
    "run_all_python_lessons.py",
    "run_all_notebooks.py",
    "pg_connect.py",  # needs Postgres; tested via docker compose
}



def discover(include_libs: bool) -> list[Path]:
    files: list[Path] = []
    for p in sorted(ROOT.rglob("*.py")):
        if ".venv" in p.parts or "__pycache__" in p.parts:
            continue
        if p.name.startswith("run_all_"):
            continue
        if not include_libs and p.name in SKIP_DEFAULT:
            continue
        if p.name == "run_all_python_lessons.py":
            continue
        files.append(p)
    return files


def run_one(py: Path, python: str) -> tuple[bool, str, float]:
    start = time.perf_counter()
    proc = subprocess.run(
        [python, py.name],
        cwd=str(py.parent),
        capture_output=True,
        text=True,
    )
    elapsed = time.perf_counter() - start
    out = (proc.stdout or "") + (proc.stderr or "")
    return proc.returncode == 0, out, elapsed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--include-libs",
        action="store_true",
        help="Also run sql_sandbox.py / template stub",
    )
    parser.add_argument(
        "--python",
        default=str(ROOT / ".venv" / "bin" / "python"),
        help="Python interpreter (default: .venv)",
    )
    args = parser.parse_args()

    python = args.python
    if not Path(python).exists():
        python = sys.executable
        print(f"WARN: venv python missing; using {python}", file=sys.stderr)

    files = discover(args.include_libs)
    report_dir = ROOT / "_meta" / "test-reports"
    report_dir.mkdir(parents=True, exist_ok=True)
    report = report_dir / f"python_run_{time.strftime('%Y%m%d_%H%M%S')}.txt"

    passed = failed = 0
    lines: list[str] = []
    for f in files:
        ok, out, elapsed = run_one(f, python)
        rel = f.relative_to(ROOT)
        status = "PASS" if ok else "FAIL"
        if ok:
            passed += 1
        else:
            failed += 1
        header = f"{status} {rel} ({elapsed:.2f}s)"
        print(header)
        lines.append(header)
        if not ok:
            lines.append(out[-2000:])
            print(out[-500:], file=sys.stderr)

    summary = f"SUMMARY PASS={passed} FAIL={failed} TOTAL={len(files)}"
    print(summary)
    lines.append(summary)
    report.write_text("\n".join(lines) + "\n")
    print(f"Wrote {report.relative_to(ROOT)}")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
