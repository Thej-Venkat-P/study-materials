"""Tests for inventory.py. Every test that touches a file uses pytest's ``tmp_path`` folder."""

import dataclasses
import json

import pytest

from inventory import (
    DuplicateProductError,
    InsufficientStockError,
    Inventory,
    InventoryError,
    Movement,
    Product,
    UnknownProductError,
    load_inventory,
    low_stock,
    low_stock_report,
    main,
    save_inventory,
    stock_table,
    total_value,
)


@pytest.fixture
def shop():
    """A small inventory with one healthy and one low-stock product."""
    inv = Inventory()
    inv.add_product(Product("NB-A5", "Notebook A5", 4.5, quantity=40, reorder_level=10, category="paper"))
    inv.add_product(Product("MUG-01", "Enamel mug", 8.0, quantity=4, reorder_level=5, category="kitchen"))
    return inv


# ── Product ────────────────────────────────────────────────────────────────────────────


@pytest.mark.parametrize(
    "kwargs",
    [
        {"sku": "nb-a5"},  # lower case
        {"sku": "NB A5"},  # space
        {"sku": ""},
        {"name": "  "},
        {"price": -1},
        {"quantity": -2},
        {"reorder_level": -1},
    ],
)
def test_invalid_products_are_rejected(kwargs):
    fields = {"sku": "NB-A5", "name": "Notebook", "price": 4.5} | kwargs
    with pytest.raises(ValueError):
        Product(**fields)


def test_products_are_immutable_values():
    p = Product("NB-A5", "Notebook", 4.5, 3)
    assert p == Product("NB-A5", "Notebook", 4.5, 3)
    assert p.value == pytest.approx(13.5) and p.needs_reorder
    with pytest.raises(dataclasses.FrozenInstanceError):
        p.quantity = 100


# ── rules ──────────────────────────────────────────────────────────────────────────────


def test_selling_and_receiving_update_stock_and_history(shop):
    shop.sell("nb-a5", 15)  # SKU lookups ignore case
    shop.receive("NB-A5", 5)
    assert shop.get("NB-A5").quantity == 30
    assert shop.history[-2:] == [Movement("NB-A5", -15, 25, "sale"), Movement("NB-A5", 5, 30, "delivery")]


def test_selling_more_than_in_stock_raises_and_changes_nothing(shop):
    with pytest.raises(InsufficientStockError) as info:
        shop.sell("MUG-01", 5)
    assert (info.value.requested, info.value.available) == (5, 4)
    assert str(info.value) == "cannot sell 5 × MUG-01: only 4 in stock"
    assert shop.get("MUG-01").quantity == 4
    assert len(shop.history) == 2  # only the two opening-stock movements


@pytest.mark.parametrize("quantity", [0, -3, 2.5, True, "3"])
def test_quantities_must_be_positive_whole_numbers(shop, quantity):
    with pytest.raises(ValueError):
        shop.receive("NB-A5", quantity)


def test_unknown_and_duplicate_skus(shop):
    with pytest.raises(UnknownProductError, match="no product with SKU TOTE-01"):
        shop.sell("tote-01", 1)
    with pytest.raises(DuplicateProductError):
        shop.add_product(Product("MUG-01", "Another mug", 5.0))
    assert issubclass(UnknownProductError, InventoryError)


def test_container_protocol(shop):
    assert len(shop) == 2
    assert "mug-01" in shop and "TOTE-01" not in shop
    assert [p.sku for p in shop] == ["NB-A5", "MUG-01"]


# ── reports ────────────────────────────────────────────────────────────────────────────


def test_total_value_and_low_stock(shop):
    assert total_value(shop) == 212.0  # 40 × 4.50 + 4 × 8.00
    assert [p.sku for p in low_stock(shop)] == ["MUG-01"]
    shop.sell("NB-A5", 30)  # 10 left: at the reorder level counts as low
    assert [p.sku for p in low_stock(shop)] == ["MUG-01", "NB-A5"]  # MUG-01 is 1 below, NB-A5 0 below


def test_text_reports(shop):
    table = stock_table(shop)
    assert table.splitlines()[2].endswith("LOW") and "212.00" in table
    assert low_stock_report(shop).startswith("Low stock (1 products):")
    assert low_stock_report(Inventory()) == "No product is at or below its reorder level."


# ── saving and loading ─────────────────────────────────────────────────────────────────


def test_save_and_load_round_trip(shop, tmp_path):
    shop.sell("MUG-01", 2)
    path = tmp_path / "inv.json"
    save_inventory(shop, path)
    loaded = load_inventory(path)
    assert list(loaded) == list(shop)
    assert loaded.history == shop.history
    assert [p.name for p in tmp_path.iterdir()] == ["inv.json"]  # no temporary file left


def test_loading_a_missing_file_gives_an_empty_inventory(tmp_path):
    assert len(load_inventory(tmp_path / "none.json")) == 0


@pytest.mark.parametrize(
    "data",
    [
        [],  # not a dictionary
        {"products": []},  # no history
        {"products": [{"sku": "A-1", "name": "x", "price": 1, "colour": "red"}], "history": []},
        {"products": [{"sku": "A-1", "name": "x", "price": -1}], "history": []},  # fails validation
    ],
)
def test_loading_a_bad_file_raises_value_error(tmp_path, data):
    path = tmp_path / "bad.json"
    path.write_text(json.dumps(data), encoding="utf-8")
    with pytest.raises(ValueError):
        load_inventory(path)


# ── command line ───────────────────────────────────────────────────────────────────────


def test_command_line_session(tmp_path, capsys):
    file = ["--file", str(tmp_path / "shop.json")]
    assert main([*file, "add", "nb-a5", "Notebook A5", "4.5", "--quantity", "12", "--reorder-level", "10"]) == 0
    assert main([*file, "sell", "NB-A5", "5"]) == 0
    assert main([*file, "receive", "NB-A5", "20"]) == 0
    assert main([*file, "report"]) == 0
    out = capsys.readouterr().out
    assert "Added NB-A5 (Notebook A5), 12 in stock" in out
    assert "Sold 5 × NB-A5, 7 left" in out and "now 27 in stock" in out
    assert "No product is at or below its reorder level." in out


def test_command_line_errors_exit_with_1(tmp_path, capsys):
    file = ["--file", str(tmp_path / "shop.json")]
    main([*file, "add", "MUG-01", "Enamel mug", "8", "--quantity", "2"])
    assert main([*file, "sell", "MUG-01", "3"]) == 1
    assert main([*file, "add", "bad sku", "Thing", "1"]) == 1
    err = capsys.readouterr().err.splitlines()
    assert err[0] == "error: cannot sell 3 × MUG-01: only 2 in stock"
    assert err[1].startswith("error: invalid SKU 'BAD SKU'")
