"""Smoke: generators."""
def countdown(n):
    while n > 0:
        yield n
        n -= 1

def main():
    assert list(countdown(3)) == [3, 2, 1]
    assert list((x * x for x in range(4))) == [0, 1, 4, 9]
    print("ok")
if __name__ == "__main__":
    main()
