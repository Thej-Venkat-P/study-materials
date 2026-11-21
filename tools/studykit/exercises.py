"""Friendly self-checks for exercises.

They print feedback and return a Result (truthy when passed) but never raise, so "Run All" always
finishes even when an exercise isn't solved yet.

    def fizzbuzz(n):
        raise NotImplementedError   # ← your code here

    check(fizzbuzz, [((3,), "Fizz"), ((5,), "Buzz"), ((15,), "FizzBuzz"), ((7,), "7")])
"""

from __future__ import annotations

import math
from collections.abc import Callable, Iterable
from typing import Any


class Result:
    """Outcome of a check: behaves like True/False, but shows nothing as the last line of a
    notebook cell (the ✓/✗ message has already been printed)."""

    __slots__ = ("passed",)

    def __init__(self, passed: bool) -> None:
        self.passed = bool(passed)

    def __bool__(self) -> bool:
        return self.passed

    def __eq__(self, other: object) -> bool:
        return self.passed == bool(other)

    def __hash__(self) -> int:
        return hash(self.passed)

    def __repr__(self) -> str:
        return f"Result({self.passed})"

    def _ipython_display_(self) -> None:  # IPython calls this instead of printing the repr
        return None


def _plain(value: Any) -> Any:
    """NumPy/PyTorch arrays and scalars → plain Python (nested lists, floats, ints), so `==` gives one bool."""
    tolist = getattr(value, "tolist", None)
    if callable(tolist) and type(value).__module__.split(".")[0] in ("numpy", "torch"):
        return tolist()
    return value


def _real_if_whole(value: Any) -> Any:
    """3+0j → 3.0 (np.linalg.eig returns complex numbers even when every eigenvalue is real)."""
    return value.real if isinstance(value, complex) and abs(value.imag) <= 1e-12 * max(1.0, abs(value.real)) else value


def _same(actual: Any, expected: Any, rel_tol: float) -> bool:
    actual, expected = _real_if_whole(_plain(actual)), _real_if_whole(_plain(expected))
    if isinstance(expected, float) or isinstance(actual, float):
        try:
            return math.isclose(float(actual), float(expected), rel_tol=rel_tol, abs_tol=1e-9)
        except (TypeError, ValueError):
            return False
    if isinstance(expected, (list, tuple)) and isinstance(actual, (list, tuple)):
        return len(actual) == len(expected) and all(_same(a, e, rel_tol) for a, e in zip(actual, expected))
    try:
        return bool(actual == expected)
    except Exception:  # noqa: BLE001 - comparing arbitrary user values
        return False


def _call(fn: Callable[..., Any], case: tuple) -> tuple[Any, Any]:
    """Return (args_repr_source, expected) and the actual result for one case."""
    if len(case) == 3:
        args, kwargs, expected = case
    else:
        (args, expected), kwargs = case, {}
    if not isinstance(args, tuple):
        args = (args,)
    return (args, kwargs, expected), fn(*args, **kwargs)


def check(
    fn: Callable[..., Any],
    cases: Iterable[tuple],
    *,
    name: str | None = None,
    rel_tol: float = 1e-6,
    show: int = 3,
) -> Result:
    """Run ``fn`` on each case and report.

    cases: ``[(args, expected), ...]`` or ``[(args, kwargs, expected), ...]``; a single
    positional argument may be given without a tuple: ``(5, "Buzz")``.
    """
    label = name or getattr(fn, "__name__", "function")
    cases = list(cases)
    failures: list[str] = []
    for case in cases:
        try:
            (args, kwargs, expected), actual = _call(fn, case)
        except NotImplementedError:
            print(f"… {label}: not attempted yet (it raises NotImplementedError).")
            return Result(False)
        except Exception as exc:  # noqa: BLE001 - report any learner error
            failures.append(f"{label}{case[0]!r} raised {type(exc).__name__}: {exc}")
            continue
        if not _same(actual, expected, rel_tol):
            arg_text = ", ".join([repr(a) for a in args] + [f"{k}={v!r}" for k, v in kwargs.items()])
            failures.append(f"{label}({arg_text}) returned {actual!r}, expected {expected!r}")
    if not failures:
        print(f"✓ {label}: all {len(cases)} checks passed.")
        return Result(True)
    print(f"✗ {label}: {len(cases) - len(failures)}/{len(cases)} checks passed.")
    for line in failures[:show]:
        print("   ", line)
    return Result(False)


def _has_placeholder(value: Any) -> bool:
    """True if ``...`` appears anywhere in the answer (also inside a list, tuple, set or dict)."""
    if value is ...:
        return True
    if isinstance(value, (list, tuple, set, frozenset)):
        return any(_has_placeholder(v) for v in value)
    if isinstance(value, dict):
        return any(_has_placeholder(v) for v in value.values())
    return False


def check_value(actual: Any, expected: Any, *, name: str = "answer", rel_tol: float = 1e-6) -> Result:
    """Check a single value. ``...`` (Ellipsis, also inside a list/dict) or None means "not attempted yet"."""
    if actual is None or _has_placeholder(actual):
        print(f"… {name}: not attempted yet — replace the ... with your answer.")
        return Result(False)
    if _same(actual, expected, rel_tol):
        print(f"✓ {name}: correct.")
        return Result(True)
    print(f"✗ {name}: got {actual!r}, expected {expected!r}.")
    return Result(False)
