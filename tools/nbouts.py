#!/usr/bin/env python3
"""Print the text outputs of a notebook's code cells, to proof-read the prose against them.

    python tools/nbouts.py lesson.ipynb          # every code cell that printed something
    python tools/nbouts.py lesson.ipynb 12       # skip the first 12 code cells

Each block starts with the cell's number and first line. Error tracebacks are shortened and
image outputs are left out (look at the contact sheet written by tools/ship.py for those).
After writing "What just happened" paragraphs, run this and check that every number, order and
claim in the prose matches what the code really printed.
"""

from __future__ import annotations

import json
import re
import sys

ANSI = re.compile(r"\x1b\[[0-9;]*m")


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    nb = json.load(open(sys.argv[1], encoding="utf-8"))
    skip = int(sys.argv[2]) if len(sys.argv) > 2 else 0
    n = 0
    for cell in nb["cells"]:
        if cell["cell_type"] != "code":
            continue
        n += 1
        if n <= skip:
            continue
        parts = []
        for out in cell.get("outputs", []):
            if out["output_type"] == "error":
                parts.append(ANSI.sub("", "\n".join(out["traceback"]))[-260:])
            elif "text" in out:
                parts.append("".join(out["text"]).rstrip())
            elif "text/plain" in out.get("data", {}) and "image/png" not in out["data"]:
                parts.append("".join(out["data"]["text/plain"]))
        if parts:
            first = "".join(cell["source"]).strip().splitlines()[0][:70]
            print(f"[{n}] {first}\n" + "\n".join(parts))
    return 0


if __name__ == "__main__":
    sys.exit(main())
