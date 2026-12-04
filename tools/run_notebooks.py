#!/usr/bin/env python3
"""Execute lesson notebooks top to bottom and save their outputs in place.

    python tools/run_notebooks.py                     # every notebook in the track folders
    python tools/run_notebooks.py 01-python/01-basics # a folder
    python tools/run_notebooks.py path/to/lesson.ipynb --no-save

A notebook FAILs if any cell raises (also while its figure is drawn after the cell ran;
cells tagged "raises-exception" may raise), and is SLOW if it takes longer than --budget seconds
(default 120, the lesson standard). Exit code is 1 if anything failed or was slow.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
import time
import uuid
from pathlib import Path

import nbformat
from jupyter_client.manager import KernelManager
from jupyter_core.paths import jupyter_runtime_dir
from nbclient import NotebookClient
from nbclient.exceptions import CellExecutionError

sys.path.insert(0, str(Path(__file__).resolve().parent))
from lessonlib import REPO, SKIP_DIRS, rel, track_dirs  # noqa: E402

KERNELSPEC = {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}


def find_notebooks(targets: list[str]) -> list[Path]:
    roots = [Path(t) for t in targets] if targets else track_dirs(REPO)
    found: set[Path] = set()
    for t in roots:
        t = t if t.is_absolute() else Path.cwd() / t
        if t.is_file() and t.suffix == ".ipynb":
            found.add(t.resolve())
        elif t.is_dir():
            for p in t.rglob("*.ipynb"):
                parts = p.relative_to(t).parts
                if any(x in SKIP_DIRS or x.startswith(".x-") for x in parts):
                    continue
                if ".private." in p.name:  # learners' own experiment copies are never executed/overwritten
                    continue
                found.add(p.resolve())
    return sorted(found)


def unexpected_errors(nb: nbformat.NotebookNode) -> str:
    """An error output in a cell not tagged "raises-exception". nbclient only fails a cell whose own
    code raises; an error raised afterwards, while IPython draws the cell's figure (a post-execute
    hook), is saved as an error output in a cell that otherwise counts as having run fine."""
    n = 0
    for cell in nb.cells:
        if cell.cell_type != "code":
            continue
        n += 1
        if "raises-exception" in cell.get("metadata", {}).get("tags", []):
            continue
        for out in cell.get("outputs", []):
            if out.get("output_type") == "error":
                return f"code cell {n} has an error output: {out.get('ename')}: {out.get('evalue', '')}"[:300]
    return ""


def run_one(path: Path, cell_timeout: int, save: bool) -> tuple[str, float, str]:
    nb = nbformat.read(path, as_version=4)
    # Local IPC sockets (no TCP port, no "unencrypted TCP" warning). The socket prefix must be an
    # absolute path: the kernel starts in the notebook's folder, the client runs from elsewhere.
    runtime = Path(jupyter_runtime_dir())
    runtime.mkdir(parents=True, exist_ok=True)
    km = KernelManager(kernel_name="python3", transport="ipc", ip=str(runtime / f"nbrun-{uuid.uuid4().hex[:10]}"))
    client = NotebookClient(
        nb,
        km=km,
        timeout=cell_timeout,
        record_timing=False,
        resources={"metadata": {"path": str(path.parent)}},
    )
    start = time.perf_counter()
    try:
        client.execute()
    except CellExecutionError as exc:
        last = re.sub(r"\x1b\[[0-9;]*m", "", str(exc)).strip().splitlines()[-1]
        return "FAIL", time.perf_counter() - start, last[:300]
    except Exception as exc:  # noqa: BLE001 - kernel/timeouts
        return "FAIL", time.perf_counter() - start, f"{type(exc).__name__}: {exc}"[:300]
    finally:
        # we own this kernel manager, so nbclient won't stop the kernel: do it here
        # (this also removes the IPC socket and connection files)
        if km.has_kernel:
            km.shutdown_kernel(now=True)
        km.cleanup_resources()
    elapsed = time.perf_counter() - start
    if error := unexpected_errors(nb):
        return "FAIL", elapsed, f"{error} (raised while drawing the cell's output, e.g. its figure)"
    if save:
        nb.metadata["kernelspec"] = dict(KERNELSPEC)
        for cell in nb.cells:
            cell.metadata.pop("execution", None)
        nbformat.validate(nb)
        nbformat.write(nb, path)
    return "PASS", elapsed, ""


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("paths", nargs="*", help="notebooks or folders (default: all track folders)")
    ap.add_argument("--budget", type=float, default=120.0, help="seconds per notebook before it counts as SLOW")
    ap.add_argument("--cell-timeout", type=int, default=600, help="seconds a single cell may run")
    ap.add_argument("--no-save", action="store_true", help="execute without writing outputs back")
    args = ap.parse_args(argv)

    os.environ["PYTHONHASHSEED"] = "0"
    os.environ.pop("MPLBACKEND", None)  # let the kernel use the inline backend so plots are captured
    notebooks = find_notebooks(args.paths)
    if not notebooks:
        print("no notebooks found")
        return 0
    bad = 0
    for nb_path in notebooks:
        status, secs, detail = run_one(nb_path, args.cell_timeout, save=not args.no_save)
        if status == "PASS" and secs > args.budget:
            status = "SLOW"
        if status != "PASS":
            bad += 1
        print(f"{status:4s}  {secs:6.1f}s  {rel(nb_path)}" + (f"\n      {detail}" if detail else ""))
    print(f"\n{len(notebooks)} notebooks: {len(notebooks) - bad} passed, {bad} failed/slow")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
