"""Smoke: dicts sets."""
def main() -> None:
    d = {"a": 1}
    d["b"] = 2
    assert d.get("c", 0) == 0
    assert {1, 2} | {2, 3} == {1, 2, 3}
    print("ok", d)
if __name__ == "__main__":
    main()
