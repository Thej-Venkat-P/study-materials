#!/usr/bin/env python3
"""Check the Rust workspace in 09-rust/code.

    python tools/check_rust.py

Steps: rustfmt check → clippy (examples + solutions, warnings are errors) → build everything
(exercises must compile even though their tests fail until solved) → run every example
binary → test the solutions crate → clippy + test every project crate in code/projects/
(each project is its own workspace member). Exit code 1 if any step fails.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

WORKSPACE = Path(__file__).resolve().parents[1] / "09-rust" / "code"


def cargo() -> str:
    found = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
    if not Path(found).exists():
        raise SystemExit("cargo not found — install Rust with rustup (see README.md → Setup)")
    return found


def run(step: str, cmd: list[str]) -> bool:
    proc = subprocess.run(cmd, cwd=WORKSPACE, capture_output=True, text=True)
    ok = proc.returncode == 0
    print(f"{'PASS' if ok else 'FAIL'}  {step}")
    if not ok:
        tail = (proc.stdout + proc.stderr).strip().splitlines()[-25:]
        print("\n".join("      " + ln for ln in tail))
    return ok


def main() -> int:
    if not (WORKSPACE / "Cargo.toml").exists():
        print(f"no workspace at {WORKSPACE}")
        return 1
    c = cargo()
    os.environ.setdefault("CARGO_TERM_COLOR", "never")
    results = [
        run("cargo fmt --check", [c, "fmt", "--all", "--", "--check"]),
        run("clippy (examples, solutions)", [c, "clippy", "-q", "-p", "examples", "-p", "solutions", "--all-targets", "--", "-D", "warnings"]),
        run("build workspace (incl. exercises + their tests)", [c, "test", "-q", "--workspace", "--no-run"]),
    ]
    bins = sorted(p.stem for p in (WORKSPACE / "examples" / "src" / "bin").glob("*.rs"))
    for b in bins:
        results.append(run(f"run example {b}", [c, "run", "-q", "-p", "examples", "--bin", b]))
    results.append(run("test solutions", [c, "test", "-q", "-p", "solutions"]))
    for manifest in sorted((WORKSPACE / "projects").glob("*/Cargo.toml")):
        name = re.search(r'^name\s*=\s*"([^"]+)"', manifest.read_text(), re.M)[1]
        results.append(run(f"clippy project {name}", [c, "clippy", "-q", "-p", name, "--all-targets", "--", "-D", "warnings"]))
        results.append(run(f"test project {name}", [c, "test", "-q", "-p", name]))
    failed = results.count(False)
    print(f"\n{len(results)} steps: {len(results) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
