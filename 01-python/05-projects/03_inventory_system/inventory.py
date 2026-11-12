"""A small inventory (stock-keeping) system for a shop: products, stock movements, rules, reports.

    python inventory.py add NB-A5 "Notebook A5" 4.50 --quantity 40 --reorder-level 10
    python inventory.py receive NB-A5 25          # a delivery arrives
    python inventory.py sell NB-A5 3              # a sale
    python inventory.py report                    # stock table, total value and low-stock list
    python inventory.py --file shop.json report   # another stock file (default: inventory.json)

Design:

* ``Product`` and ``Movement`` are frozen dataclasses: plain, validated, immutable records.
* ``Inventory`` owns the products and is the only place where stock changes. Every change is
  checked against the rules (known SKU, positive quantity, enough stock) and logged as a
  ``Movement``. Rule violations raise subclasses of ``InventoryError``; bad numbers raise
  ``ValueError``.
* Everything that only *reads* an inventory lives outside the class and uses its public
  interface: ``total_value``, ``low_stock``, the JSON storage functions (``save_inventory``,
  ``load_inventory``, write-then-rename) and the text reports. ``main`` is the command line.
"""

import argparse
import json
import os
import re
import sys
from dataclasses import asdict, dataclass, replace
from pathlib import Path

DEFAULT_FILE = "inventory.json"
SKU_RE = re.compile(r"[A-Z0-9]+(?:-[A-Z0-9]+)*")  # e.g. NB-A5, CAL-27


# ── errors ─────────────────────────────────────────────────────────────────────────────


class InventoryError(Exception):
    """Base class of every rule violation in the inventory."""


class UnknownProductError(InventoryError):
    """No product has the requested SKU."""


class DuplicateProductError(InventoryError):
    """A product with this SKU already exists."""


class InsufficientStockError(InventoryError):
    """A sale asks for more units than are in stock."""

    def __init__(self, sku: str, requested: int, available: int):
        super().__init__(f"cannot sell {requested} × {sku}: only {available} in stock")
        self.sku, self.requested, self.available = sku, requested, available


# ── records ────────────────────────────────────────────────────────────────────────────


@dataclass(frozen=True)
class Product:
    """One product line. Immutable: a change of stock creates a new Product (``replace``)."""

    sku: str  # stock-keeping unit: upper-case letters and digits, dash-separated
    name: str
    price: float  # selling price per unit
    quantity: int = 0
    reorder_level: int = 5  # at or below this quantity the product should be re-ordered
    category: str = "general"

    def __post_init__(self):
        if not SKU_RE.fullmatch(self.sku):
            raise ValueError(f"invalid SKU {self.sku!r}: use upper-case letters, digits and dashes")
        if not self.name.strip():
            raise ValueError("a product needs a name")
        if self.price < 0:
            raise ValueError(f"price must not be negative, got {self.price}")
        if self.quantity < 0 or self.reorder_level < 0:
            raise ValueError("quantity and reorder level must not be negative")

    @property
    def value(self) -> float:
        """Stock value of this product: price × quantity."""
        return self.price * self.quantity

    @property
    def needs_reorder(self) -> bool:
        """True when the stock is at or below the reorder level."""
        return self.quantity <= self.reorder_level


@dataclass(frozen=True)
class Movement:
    """One change of stock: +units for deliveries and returns, -units for sales."""

    sku: str
    change: int
    balance: int  # the quantity in stock after this movement
    reason: str


# ── the inventory ──────────────────────────────────────────────────────────────────────


class Inventory:
    """All products by SKU, plus the history of every stock movement. Enforces the rules."""

    def __init__(self):
        self._products: dict[str, Product] = {}  # private: change stock only through methods
        self.history: list[Movement] = []

    # -- looking things up -------------------------------------------------------------

    def __len__(self) -> int:
        return len(self._products)

    def __iter__(self):
        return iter(self._products.values())

    def __contains__(self, sku: str) -> bool:
        return sku.strip().upper() in self._products

    def get(self, sku: str) -> Product:
        """Return the product with this SKU (case and surrounding spaces don't matter)."""
        key = sku.strip().upper()
        try:
            return self._products[key]
        except KeyError:
            raise UnknownProductError(f"no product with SKU {key}") from None

    # -- changing stock ----------------------------------------------------------------

    def add_product(self, product: Product) -> Product:
        """Add a new product; its starting quantity is logged as "opening stock"."""
        if product.sku in self._products:
            raise DuplicateProductError(f"a product with SKU {product.sku} already exists")
        self._products[product.sku] = product
        self.history.append(Movement(product.sku, product.quantity, product.quantity, "opening stock"))
        return product

    def receive(self, sku: str, quantity: int, reason: str = "delivery") -> Product:
        """Add ``quantity`` units to the stock of a product and return the updated product."""
        return self._change(sku, _positive(quantity), reason)

    def sell(self, sku: str, quantity: int) -> Product:
        """Remove ``quantity`` units; raise InsufficientStockError if there are not enough."""
        product = self.get(sku)
        quantity = _positive(quantity)
        if quantity > product.quantity:
            raise InsufficientStockError(product.sku, quantity, product.quantity)
        return self._change(sku, -quantity, "sale")

    def _change(self, sku: str, change: int, reason: str) -> Product:
        """The single place where stock changes: replace the record and log the movement."""
        old = self.get(sku)
        new = replace(old, quantity=old.quantity + change)  # replace() re-runs the validation
        self._products[new.sku] = new
        self.history.append(Movement(new.sku, change, new.quantity, reason))
        return new


def _positive(quantity: int) -> int:
    """Return ``quantity`` if it is a whole number above zero, else raise ValueError."""
    if isinstance(quantity, bool) or not isinstance(quantity, int) or quantity <= 0:
        raise ValueError(f"quantity must be a whole number above zero, got {quantity!r}")
    return quantity


# ── read-only views and storage (they use only the public interface) ──────────────────


def total_value(inventory: Inventory) -> float:
    """Value of all stock, rounded to cents."""
    return round(sum(p.value for p in inventory), 2)


def low_stock(inventory: Inventory) -> list[Product]:
    """Products at or below their reorder level, the most urgent (largest shortfall) first."""
    return sorted((p for p in inventory if p.needs_reorder), key=lambda p: (p.quantity - p.reorder_level, p.sku))


def inventory_to_dict(inventory: Inventory) -> dict:
    """Everything as plain dictionaries and lists, ready for JSON."""
    return {"products": [asdict(p) for p in inventory], "history": [asdict(m) for m in inventory.history]}


def inventory_from_dict(data: dict) -> Inventory:
    """Rebuild an inventory from ``inventory_to_dict`` output; every record is validated again."""
    inventory = Inventory()
    try:
        for item in data["products"]:
            inventory.add_product(Product(**item))  # validation + duplicate check
        inventory.history = [Movement(**m) for m in data["history"]]  # the saved history replaces the log
    except (KeyError, TypeError) as error:  # a missing key, or an unknown/missing field
        raise ValueError(f"not an inventory file ({type(error).__name__}: {error})") from error
    return inventory


def save_inventory(inventory: Inventory, path: str | Path) -> None:
    """Write the inventory as JSON: to a temporary file first, then rename it (atomic)."""
    path = Path(path)
    tmp = path.with_name(path.name + ".tmp")
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(inventory_to_dict(inventory), f, indent=2, ensure_ascii=False)
        f.write("\n")
    os.replace(tmp, path)


def load_inventory(path: str | Path) -> Inventory:
    """Read an inventory saved with ``save_inventory``; a missing file gives an empty one."""
    path = Path(path)
    if not path.exists():
        return Inventory()
    with open(path, encoding="utf-8") as f:
        return inventory_from_dict(json.load(f))


# ── text reports ───────────────────────────────────────────────────────────────────────


def stock_table(inventory: Inventory) -> str:
    """All products as an aligned table, low-stock rows marked, with the total value."""
    lines = [f"{'SKU':<9}{'Name':<20}{'Qty':>5}{'Reorder':>9}{'Price':>8}{'Value':>9}"]
    for p in inventory:
        flag = "  LOW" if p.needs_reorder else ""
        lines.append(f"{p.sku:<9}{p.name:<20}{p.quantity:>5}{p.reorder_level:>9}{p.price:>8.2f}{p.value:>9.2f}{flag}")
    lines.append(f"{'total stock value':>51}{total_value(inventory):>9.2f}")
    return "\n".join(lines)


def low_stock_report(inventory: Inventory) -> str:
    """The products to re-order, most urgent first."""
    low = low_stock(inventory)
    if not low:
        return "No product is at or below its reorder level."
    lines = [f"Low stock ({len(low)} products):"]
    lines += [f"  {p.sku:<9}{p.name:<20}{p.quantity:>4} left, reorder level {p.reorder_level}" for p in low]
    return "\n".join(lines)


# ── command line ───────────────────────────────────────────────────────────────────────


def build_parser() -> argparse.ArgumentParser:
    """A global --file option and the sub-commands add, receive, sell and report."""
    parser = argparse.ArgumentParser(prog="inventory.py", description="Keep track of a shop's stock in a JSON file.")
    parser.add_argument("--file", default=DEFAULT_FILE, help=f"inventory file (default: {DEFAULT_FILE})")
    commands = parser.add_subparsers(dest="command", required=True, metavar="COMMAND")

    add = commands.add_parser("add", help="add a new product")
    add.add_argument("sku", help="stock-keeping unit, e.g. NB-A5")
    add.add_argument("name", help="product name")
    add.add_argument("price", type=float, help="selling price per unit")
    add.add_argument("--quantity", type=int, default=0, help="opening stock (default: 0)")
    add.add_argument("--reorder-level", type=int, default=5, help="re-order at or below this (default: 5)")
    add.add_argument("--category", default="general", help="product category (default: general)")

    for name, text in (("receive", "add delivered units to the stock"), ("sell", "remove sold units from the stock")):
        sub = commands.add_parser(name, help=text)
        sub.add_argument("sku", help="the product's SKU")
        sub.add_argument("quantity", type=int, help="number of units")

    commands.add_parser("report", help="show the stock table and the low-stock list")
    return parser


def main(argv: list[str] | None = None) -> int:
    """Run one command; return the exit code (0 = success, 1 = a rule or a value was violated)."""
    args = build_parser().parse_args(argv)
    try:
        inventory = load_inventory(args.file)
        match args.command:
            case "add":
                product = Product(args.sku.strip().upper(), args.name, args.price, args.quantity,
                                  args.reorder_level, args.category)
                inventory.add_product(product)
                print(f"Added {product.sku} ({product.name}), {product.quantity} in stock")
            case "receive":
                product = inventory.receive(args.sku, args.quantity)
                print(f"Received {args.quantity} × {product.sku}, now {product.quantity} in stock")
            case "sell":
                product = inventory.sell(args.sku, args.quantity)
                print(f"Sold {args.quantity} × {product.sku}, {product.quantity} left")
            case "report":
                print(stock_table(inventory))
                print()
                print(low_stock_report(inventory))
                return 0  # nothing changed
        save_inventory(inventory, args.file)
    except (InventoryError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
