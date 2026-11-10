#!/usr/bin/env python3
"""Write the sample shop database to ``shop.db`` next to this script.

Use the file with GUI tools such as DB Browser for SQLite (https://sqlitebrowser.org/).
Lessons don't need it: they call ``studykit.datasets.shop_db()``, which builds a fresh
in-memory copy every time. Run from anywhere:

    .venv/bin/python 02-core-cs/01-databases/data/build_shop_db.py
"""

from pathlib import Path

from studykit.datasets import shop_db

if __name__ == "__main__":
    out = Path(__file__).with_name("shop.db")
    shop_db(out).close()
    print(f"wrote {out}")
