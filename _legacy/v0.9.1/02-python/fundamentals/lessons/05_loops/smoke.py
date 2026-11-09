"""Smoke: loops."""
def main() -> None:
    total = 0
    for i in range(1, 6):
        total += i
    assert total == 15
    n, steps = 1, 0
    while n <= 1000:
        n *= 2
        steps += 1
    print("ok", total, steps, n)
if __name__ == "__main__":
    main()
