#!/usr/bin/env python3
"""kb_id: meta-test-run-nb | version: 1.0 | status: active | added: 2026-07-19

Execute all lesson notebooks non-interactively.

Usage:
  .venv/bin/python _meta/run_all_notebooks.py
"""

from __future__ import annotations

import os
import sys
import time
import traceback
from pathlib import Path

os.environ.setdefault("MPLBACKEND", "Agg")

ROOT = Path(__file__).resolve().parents[1]


def main() -> int:
    import nbformat
    from nbclient import NotebookClient

    nbs = sorted(
        p
        for p in ROOT.rglob("*.ipynb")
        if ".venv" not in p.parts
        and ".ipynb_checkpoints" not in p.parts
        and "lesson_notebook_stub" not in p.name
    )

    report_dir = ROOT / "_meta" / "test-reports"
    report_dir.mkdir(parents=True, exist_ok=True)
    report = report_dir / f"notebook_run_{time.strftime('%Y%m%d_%H%M%S')}.txt"

    passed = failed = 0
    lines: list[str] = []
    for nb_path in nbs:
        rel = nb_path.relative_to(ROOT)
        try:
            nb = nbformat.read(nb_path, as_version=4)
            client = NotebookClient(
                nb,
                timeout=120,
                kernel_name="python3",
                resources={"metadata": {"path": str(nb_path.parent)}},
            )
            client.execute()
            msg = f"PASS {rel}"
            print(msg)
            lines.append(msg)
            passed += 1
        except Exception as exc:  # noqa: BLE001
            msg = f"FAIL {rel}: {exc}"
            print(msg, file=sys.stderr)
            lines.append(msg)
            lines.append(traceback.format_exc()[-1500:])
            failed += 1

    summary = f"SUMMARY PASS={passed} FAIL={failed} TOTAL={len(nbs)}"
    print(summary)
    lines.append(summary)
    report.write_text("\n".join(lines) + "\n")
    # also refresh latest pointer
    (report_dir / "notebook_run_latest.txt").write_text("\n".join(lines) + "\n")
    print(f"Wrote {report.relative_to(ROOT)}")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
