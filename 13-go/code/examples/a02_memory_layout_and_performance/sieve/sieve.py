"""Counts the prime numbers below 10 million, with a plain loop and with numpy.

Run it with the course's environment, from 13-go/code:
    python examples/a02_memory_layout_and_performance/sieve/sieve.py
"""

import statistics
import time

import numpy as np


def count_primes(n: int) -> int:
    composite = bytearray(n)
    count = 0
    for i in range(2, n):
        if composite[i]:
            continue
        count += 1
        for j in range(i * i, n, i):
            composite[j] = 1
    return count


def count_primes_numpy(n: int) -> int:
    composite = np.zeros(n, dtype=bool)
    composite[:2] = True
    for i in range(2, int(n**0.5) + 1):
        if not composite[i]:
            composite[i * i :: i] = True  # the inner loop runs in C
    return n - int(np.count_nonzero(composite))


def measure(name: str, f) -> None:
    times = []
    for _ in range(7):
        start = time.perf_counter()
        count = f(10_000_000)
        times.append(time.perf_counter() - start)
    print(f"{name}: {count} primes, median {statistics.median(times) * 1000:.1f} ms")


measure("Python", count_primes)
measure("numpy", count_primes_numpy)
