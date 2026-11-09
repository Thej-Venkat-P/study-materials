"""Smoke: variables types operators."""
def main() -> None:
    a, b = 10, 3
    assert a // b == 3 and a % b == 1
    assert int("42") == 42
    print("ok", a + b, type(True).__name__)
if __name__ == "__main__":
    main()
