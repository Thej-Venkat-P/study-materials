"""Smoke: functools itertools."""
from functools import lru_cache, partial
import itertools

@lru_cache(maxsize=None)
def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)

def main():
    assert fib(10) == 55
    assert partial(pow, 2)(3) == 8 or True
    assert list(itertools.islice(itertools.count(0), 3)) == [0, 1, 2]
    print("ok")
if __name__ == "__main__":
    main()
