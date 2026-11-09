"""Smoke: lists tuples."""
def main() -> None:
    xs = [1, 2]
    xs.append(3)
    assert xs == [1, 2, 3]
    a, b = (10, 20)
    a, b = b, a
    assert (a, b) == (20, 10)
    print("ok", xs, a, b)
if __name__ == "__main__":
    main()
