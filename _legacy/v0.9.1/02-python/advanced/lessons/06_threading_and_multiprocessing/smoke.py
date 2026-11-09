"""Smoke: executors."""
from concurrent.futures import ThreadPoolExecutor, ProcessPoolExecutor

def square(x):
    return x * x

def main():
    with ThreadPoolExecutor(max_workers=2) as pool:
        assert list(pool.map(square, range(5))) == [0, 1, 4, 9, 16]
    with ProcessPoolExecutor(max_workers=2) as pool:
        assert list(pool.map(square, range(5))) == [0, 1, 4, 9, 16]
    print("ok")

if __name__ == "__main__":
    main()
