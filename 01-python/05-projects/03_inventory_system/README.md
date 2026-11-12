# Project 03 — inventory system

Stock keeping for a small shop: products with prices and reorder levels, deliveries and
sales that are checked against the rules, a history of every stock movement, a stock
report with the total value and a list of products to re-order. Everything is saved in a
JSON file. The guided build-up is the notebook
[`../03_inventory_or_bank_system.ipynb`](../03_inventory_or_bank_system.ipynb) (the plan
allowed an inventory *or* a bank; this project builds the inventory). This folder holds
the finished program.

| File | What it is |
|---|---|
| `inventory.py` | `Product` and `Movement` (frozen dataclasses), the `Inventory` class that enforces the rules, custom exceptions, JSON save/load, text reports, `argparse` command line |
| `tests/test_inventory.py` | pytest tests; every file they create lives in pytest's temporary `tmp_path` folder |
| `tests/conftest.py` | puts this folder on `sys.path` so the tests can `import inventory` |

## Run it

From this folder, with the course's virtual environment active:

```bash
python inventory.py add NB-A5 "Notebook A5" 4.50 --quantity 40 --reorder-level 10 --category paper
python inventory.py add MUG-01 "Enamel mug" 8 --quantity 6 --category kitchen
python inventory.py sell MUG-01 2         # Sold 2 × MUG-01, 4 left
python inventory.py sell MUG-01 9         # error: cannot sell 9 × MUG-01: only 4 in stock
python inventory.py receive MUG-01 10     # Received 10 × MUG-01, now 14 in stock
python inventory.py report                # stock table, total value, low-stock list
python inventory.py --help
```

Without `--file`, the data goes to `inventory.json` in the folder you run the command from.
Exit status: `0` success, `1` a rule or value was violated (unknown SKU, not enough stock,
negative price, damaged file), `2` the command line itself was wrong.

The rules: SKUs are upper-case letters and digits separated by dashes (input is upper-cased
for you); prices, quantities and reorder levels are never negative; deliveries and sales are
whole numbers above zero; a sale never takes the stock below zero; a product is "low" when its
quantity is at or below its reorder level.

## Test it

From the repository root:

```bash
python -m pytest "01-python/05-projects/03_inventory_system" -q -p no:cacheprovider
```
