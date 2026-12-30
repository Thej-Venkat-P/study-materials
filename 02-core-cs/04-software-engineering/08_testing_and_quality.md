# Testing and quality — the test pyramid, TDD, mocking, coverage and testing data and ML code

**02 · Core CS › Software engineering · Lesson 08** · ~90 min · Level: Core · Prerequisites: [lesson 07 — Git and collaboration](07_git_and_collaboration.md), [Python testing and debugging (pytest basics)](../../01-python/02-intermediate/11_testing_and_debugging.ipynb) · updated: 2026-11-20

## What you'll learn

- Explain **why** we test, and what a good automated test looks like (fast, deterministic, independent, specific).
- Describe the **test pyramid** and place **unit**, **integration** and **end-to-end** tests on it, with the costs of each.
- Practise **test-driven development (TDD)**: the red, green, refactor cycle.
- Use **test doubles** (stubs, fakes, mocks) to isolate code from the network and other slow or random things, and know when mocking goes too far.
- Read a **coverage** report and explain why 100% coverage does not mean "bug-free".
- Describe **property-based testing** and write a property test.
- Test **data and ML code**: validate data, fix seeds, use tolerance checks, compare against a baseline, and test the pipeline.

## Big picture

A **test** is a small program that runs your code and checks the result. **Automated tests** are the safety net that lets a team change code without fear: they answer "did I break anything?" in seconds instead of in production at 3 a.m. They are also the first form of documentation that cannot go out of date, because it fails when it is wrong.

An analogy: a **car's pre-flight checklist and crash-test dummies**. A checklist before every drive catches loose parts cheaply (unit tests). A test track checks that the parts work together (integration). A full drive over real roads checks everything, but it is slow, expensive and hard to diagnose when it fails (end-to-end).

| Without automated tests | With them |
|---|---|
| Each change needs a manual re-check of everything | A suite runs on every commit ([lesson 09](09_ci_cd_and_devops.md)) |
| Refactoring is scary, so code rots | Refactoring is safe: tests say whether behaviour stayed |
| Bugs return | A regression test fixes a bug *forever* |
| Reviewers must mentally run the code | Reviewers read the tests as the specification |

You met `pytest` basics in the Python track; this lesson is about *strategy*: what to test, at which level, and how to keep a suite fast and trustworthy. Quality is more than tests, too (reviews, static analysis, monitoring), and the end of the lesson places them.

## 1. Anatomy of a good test

A common shape is **Arrange, Act, Assert**: set up the inputs, call the code, check the outcome. Good tests are:

- **Fast** (milliseconds), so you run them all the time.
- **Deterministic**: same result every run. No dependence on the clock, the network, random numbers without a seed, or test order.
- **Independent**: no test relies on another having run first.
- **Specific**: when it fails, the name and message tell you what broke.
- **Testing behaviour, not implementation**: assert on what the code *does* (return values, visible effects), not on its private steps, so refactoring does not break tests.

Here is the code under test (kept in a scratch folder while writing this lesson), and a first test file:

```python
# shop.py
def apply_discount(price, percent):
    """Return price after a percentage discount (0-100)."""
    if not 0 <= percent <= 100:
        raise ValueError("percent must be between 0 and 100")
    return round(price * (1 - percent / 100), 2)


def normalize(values):
    """Scale a list of numbers to the range 0..1."""
    lo, hi = min(values), max(values)
    return [(v - lo) / (hi - lo) for v in values]
```

```python
# test_shop.py
import random

import pytest

from shop import apply_discount, normalize


def test_ten_percent_off():
    assert apply_discount(200.0, 10) == 180.0


@pytest.mark.parametrize("price, percent, expected", [(100, 0, 100), (100, 100, 0), (19.99, 50, 10.0)])
def test_discount_table(price, percent, expected):
    assert apply_discount(price, percent) == expected


def test_bad_percent_raises():
    with pytest.raises(ValueError, match="between 0 and 100"):
        apply_discount(100, 120)


def test_normalize_range():
    out = normalize([2.0, 4.0, 10.0])
    assert out == pytest.approx([0.0, 0.25, 1.0])


def test_normalize_properties_random_inputs():
    rng = random.Random(42)                      # seeded: the "random" test is repeatable
    for _ in range(200):
        xs = [rng.uniform(-1e3, 1e3) for _ in range(rng.randint(2, 20))]
        out = normalize(xs)
        assert min(out) == 0.0 and max(out) == 1.0
        assert all(0.0 <= v <= 1.0 for v in out)


def test_normalize_constant_input():
    assert normalize([5.0, 5.0, 5.0]) == [0.0, 0.0, 0.0]
```

Running `pytest -q` printed (real output, paths shortened, pytest 9.2 on Python 3.14):

```
...F...F                                                                 [100%]
=================================== FAILURES ===================================
______________________ test_discount_table[19.99-50-10.0] ______________________

price = 19.99, percent = 50, expected = 10.0
>       assert apply_discount(price, percent) == expected
E       assert 9.99 == 10.0
E        +  where 9.99 = apply_discount(19.99, 50)

________________________ test_normalize_constant_input _________________________

>       return [(v - lo) / (hi - lo) for v in values]
E       ZeroDivisionError: division by zero

shop.py:11: ZeroDivisionError
=========================== short test summary info ============================
FAILED test_shop.py::test_discount_table[19.99-50-10.0] - assert 9.99 == 10.0
FAILED test_shop.py::test_normalize_constant_input - ZeroDivisionError: divis...
2 failed, 6 passed in 0.01s
```

**What just happened:** each `.` is a pass and each `F` a failure; the summary shows `2 failed, 6 passed`. The two failures are two different kinds of finding, which is exactly what tests are for:

1. **`9.99 == 10.0`** is a bug in the *test's expectation*. `19.99 * 0.5` is `9.995`, which cannot be stored exactly in binary floating point and rounds to `9.99`. The code is behaving consistently; the author's mental arithmetic was off. (Money should use whole cents or `decimal`, a point worth raising in review.) We change the case to `(20.0, 50, 10.0)`.
2. **`ZeroDivisionError`** is a **real bug**: if every value is the same, `hi - lo` is zero. We missed that edge case when writing the function. The fix is two lines (`if hi == lo: return [0.0 for _ in values]`), after which all **8 passed**.

Note `pytest.approx` for floats (never compare floats with `==`) and `pytest.raises(..., match=...)` to assert on an error. The parametrised test runs one function against a table of cases; each row is reported separately.

## 2. The test pyramid

Tests differ in **scope**, and scope decides speed, cost and how easy a failure is to diagnose.

| Level | What it exercises | Speed | Fails because of | Count |
|---|---|---|---|---|
| **Unit** | One function or class, in isolation | milliseconds | a bug in that unit | many (hundreds to thousands) |
| **Integration** | Several parts together: code plus a database, an API client plus a stub server, a pipeline stage plus its storage | tens of ms to seconds | a bug in the interaction, config, schemas | some |
| **End-to-end (e2e)** | The whole system as a user would, through the UI or public API | seconds to minutes | anything, including timing and environment | few |

```mermaid
flowchart TD
    E2E["End-to-end: few, slow, realistic"]
    INT["Integration: some, medium"]
    UNIT["Unit: many, fast, precise"]
    E2E --> INT
    INT --> UNIT
```

*Reading the diagram:* a **pyramid** wide at the bottom. Aim for many cheap unit tests that pin down logic, a moderate layer that checks the seams between components, and a few e2e tests for the critical user journeys. The anti-pattern is the **ice-cream cone**, mostly manual or e2e tests on top of few unit tests: slow, flaky, and a failure tells you only "something is wrong somewhere". Some teams prefer a "trophy" shape with more integration tests (they catch real wiring bugs); the principle is the same: **push each check down to the cheapest level that can catch it**. Other terms: **smoke test** (a quick "does it start?" check), **regression test** (guards against a bug returning), **acceptance test** (checks a user story's Given/When/Then from [lesson 04](04_requirements_and_estimation.md)) and **contract test** (checks that a service honours the API agreed with its callers).

A **flaky test** passes and fails without a code change (typically timing, shared state, the network or randomness). Flakiness destroys trust: people start re-running red builds and ignoring them. Fix or quarantine flaky tests at once.

## 3. Test-driven development (TDD)

**TDD** writes the test *first*. The loop is short, from seconds to a few minutes:

```mermaid
flowchart LR
    R["Red: write a failing test"] --> G["Green: write the least code that passes"]
    G --> F["Refactor: clean up, tests stay green"]
    F --> R
```

*Reading the diagram:* **Red** proves the test can fail (a test that never failed proves nothing). **Green** writes the simplest code that passes, even if ugly. **Refactor** improves the design while the tests guard behaviour. Then the next small behaviour.

The `normalize` bug above, done the TDD way: the moment you think "what about constant input?" you write `test_normalize_constant_input` *before* the fix, watch it fail (red), add the two-line guard (green), then tidy. The failing test becomes a permanent regression test.

Benefits: code that is testable by design (small functions with clear inputs and outputs), a tight feedback loop, and tests that describe intent. Limits: it is a discipline, not a religion; it works best for logic with clear inputs and outputs, and less well for exploratory work (such as early data science), where you do not yet know what "right" looks like. A pragmatic approach is *test-alongside*: write tests as you go and always for bugs you fix.

## 4. Test doubles and mocking

A unit test should not call a real payment API, send e-mail or wait for a slow database. A **test double** replaces such a dependency:

| Double | What it does | Example |
|---|---|---|
| **Stub** | Returns canned answers | `get_rate` always returns `0.9` |
| **Fake** | A simple working substitute | an in-memory dictionary instead of a database |
| **Mock** | A stub that also **records calls** so you can assert on them | "`get_rate` was called once with `"USD"`" |
| **Spy** | Wraps the real thing and records calls | |

Python's standard library has `unittest.mock`; `pytest` can use it directly. The code under test calls a web service:

```python
# svc.py
import requests

def get_rate(currency):
    r = requests.get(f"https://rates.example.com/{currency}", timeout=5)
    r.raise_for_status()
    return r.json()["rate"]

def to_eur(amount, currency):
    return round(amount * get_rate(currency), 2)
```

```python
# test_svc.py
from unittest.mock import patch
import pytest
import requests
from svc import to_eur

def test_to_eur_uses_rate_without_network():
    with patch("svc.get_rate", return_value=0.9) as fake:
        assert to_eur(100, "USD") == 90.0
        fake.assert_called_once_with("USD")

def test_network_failure_propagates():
    with patch("svc.get_rate", side_effect=requests.ConnectionError("down")):
        with pytest.raises(requests.ConnectionError):
            to_eur(100, "USD")
```

Both tests passed in a real run (together with the data tests in section 7, the run printed `7 passed in 0.91s`, with no network used).

**What just happened:** `patch("svc.get_rate", ...)` temporarily replaces the name `get_rate` *in the module that uses it* (patch where it is looked up, not where it is defined: the most common mistake). The first test checks the arithmetic and that the dependency was called correctly; the second uses `side_effect` to simulate a failure that is hard to produce on demand, and checks the error is not swallowed.

**Mock sparingly.** Over-mocking produces tests that verify the mocks, not the behaviour, and that break whenever you refactor. Prefer real objects and fakes where they are cheap, mock only at the boundaries (network, clock, randomness, third-party services), and back mocked tests with a few integration tests against the real thing.

## 5. Coverage and its limits

**Code coverage** reports which lines (or branches) ran during the tests. It is a useful *negative* signal: a line that no test executes is certainly untested. It is a poor *positive* signal: a line that ran may still have been asserted on weakly or not at all.

```python
def risky_average(xs):
    return sum(xs) / len(xs)

def test_runs():
    assert risky_average([1, 2, 3]) == 2.0     # 100% line coverage, but...
```

This single test executes every line (100% line coverage) yet says nothing about `risky_average([])`, which raises `ZeroDivisionError`. Coverage cannot see inputs you never tried.

How to use coverage well:

- Use **branch coverage** (did both sides of each `if` run?) rather than only line coverage.
- Treat the number as a **flashlight, not a target**. Mandating "90%" invites tests that execute code without asserting anything (Goodhart's law again, [lesson 06](06_data_science_project_lifecycle.md)). A reasonable policy is "do not let it drop" plus review attention on uncovered new code.
- Look at *which* code is uncovered: untested error handling and edge cases are the interesting part.
- **Mutation testing** goes further: it makes small deliberate changes (flip `<` to `<=`) and checks that some test fails; a surviving mutation reveals a weak test. It is slow, so it is used selectively.

In Python, coverage is measured with the `coverage` package and the `pytest-cov` plugin (`pytest --cov=shop --cov-branch`); they are not installed in this course's environment, so this lesson shows no coverage run. Set them up as in the packaging and tooling lesson of the Python track ([10 · Packaging and tooling](../../01-python/03-advanced/10_packaging_and_tooling.ipynb)).

## 6. Property-based testing

Example-based tests check a few inputs you thought of. **Property-based tests** state a **property that must hold for all inputs** and let a tool generate hundreds of random inputs, including nasty ones, and when one fails, **shrink** it to the smallest failing example. Properties for `normalize`: the output has the same length as the input; minimum is 0 and maximum is 1; every value is in `[0, 1]`; the order is preserved.

The standard Python library for this is **Hypothesis**. It is not installed here, so the following is shown as a **non-executed example** (it needs `pip install hypothesis`):

```python
# not run here: needs `pip install hypothesis`
from hypothesis import given, strategies as st
from shop import normalize

@given(st.lists(st.floats(min_value=-1e6, max_value=1e6), min_size=2))
def test_normalize_stays_in_unit_interval(xs):
    out = normalize(xs)
    assert len(out) == len(xs)
    assert all(0.0 <= v <= 1.0 for v in out)
```

Hypothesis would quickly find the constant list (`[0.0, 0.0]`) that crashed the unfixed function and report it as the minimal failing input. You can get a taste of the idea with the standard library alone: the test `test_normalize_properties_random_inputs` in section 1 loops over 200 seeded random lists and asserts the same kind of property. It is weaker (it does not shrink and only tries what you generate), but it is deterministic and costs nothing. Property tests shine for parsers, serialisers (`decode(encode(x)) == x`), sorting, maths and anything with an obvious **invariant** or an **oracle** (a slower, simpler implementation to compare with).

## 7. Testing data and ML code

Data and ML code has extra ways to fail: the code is right but the **data** is wrong, results vary run to run, and "correct" is a statistical statement. Five kinds of test cover most of it. The code below was run for this lesson (scikit-learn, pandas, numpy; all seeds fixed).

```python
# mlcode.py (excerpt)
def validate(df):
    """Return a list of problems found in a customer table."""
    problems = []
    for col in ["age", "income", "churned"]:
        if col not in df.columns:
            problems.append(f"missing column: {col}")
    if problems:
        return problems
    if df["age"].isna().any():
        problems.append("age has missing values")
    if not df["age"].between(18, 100).all():
        problems.append("age outside 18-100")
    if (df["income"] < 0).any():
        problems.append("negative income")
    if not set(df["churned"].unique()) <= {0, 1}:
        problems.append("churned is not 0/1")
    return problems

def train(seed=0):
    X, y = make_classification(n_samples=500, n_features=5, random_state=seed)
    Xtr, Xte, ytr, yte = train_test_split(X, y, test_size=0.3, random_state=seed)
    model = LogisticRegression().fit(Xtr, ytr)
    return model, Xte, yte
```

```python
# test_ml.py
@pytest.fixture
def good():
    return pd.DataFrame({"age": [25, 40, 61], "income": [3000, 5200, 4100], "churned": [0, 1, 0]})

def test_valid_table_has_no_problems(good):
    assert validate(good) == []

def test_validation_catches_bad_rows(good):
    bad = good.copy()
    bad.loc[1, "age"] = 250
    bad.loc[2, "income"] = -5
    assert validate(bad) == ["age outside 18-100", "negative income"]

def test_training_is_deterministic():
    m1, X, _ = train(seed=0)
    m2, _, _ = train(seed=0)
    np.testing.assert_allclose(m1.predict_proba(X), m2.predict_proba(X), rtol=0, atol=1e-12)

def test_model_beats_baseline():
    model, X, y = train(seed=0)
    baseline = max(y.mean(), 1 - y.mean())          # majority-class accuracy
    assert model.score(X, y) > baseline + 0.05

def test_predictions_are_probabilities():
    model, X, _ = train(seed=0)
    p = model.predict_proba(X)
    assert p.shape == (len(X), 2)
    assert np.all((p >= 0) & (p <= 1)) and np.allclose(p.sum(axis=1), 1)
```

All five passed. On this seed the model scored 0.82 on the test split against a majority-class baseline of 0.5 (the numbers your machine prints will match to this precision because the data and split are seeded; other library versions may differ slightly).

**What just happened:** each test is one of the five kinds.

| Kind | Test above | Why it matters |
|---|---|---|
| **Data validation** (schema, ranges, missing values, allowed categories) | `validate` and its tests | Most ML bugs are data bugs; failing fast at the boundary beats a mysteriously worse model. Run such checks *in the pipeline* on every new batch as well as in tests. Tools such as Great Expectations and pandera package this idea (as of November 2026; not installed here). |
| **Determinism with seeds** | `test_training_is_deterministic` | Fix `random_state`, `np.random.seed` and framework seeds so a change in results means a change in code or data. |
| **Tolerance checks** | `assert_allclose(..., atol=1e-12)`, `pytest.approx` | Floating-point results differ in the last digits across hardware and library versions; compare with a tolerance, never `==`. Choose the tolerance from the problem, not by making the test pass. |
| **Baseline and quality gates** | `test_model_beats_baseline` | A model that cannot beat a trivial rule on a *fixed* evaluation set should not ship ([lesson 06](06_data_science_project_lifecycle.md)). Keep a small frozen evaluation set under version control. |
| **Shape and contract checks** | `test_predictions_are_probabilities` | Output shapes, ranges, no `NaN`, probabilities that sum to 1: cheap invariants that catch a broken refactor. |

More ideas: unit-test **feature functions** on tiny hand-made frames; test that a **pipeline is idempotent** (running it twice gives the same result); test **train/serve consistency** (the same features computed offline and online); test **fairness slices** (metric per group above a floor); **invariance tests** (adding irrelevant whitespace to a text should not change the label); and **monitor in production**, because tests run on yesterday's data but drift arrives tomorrow. Do not assert exact metric values from a stochastic training run (`accuracy == 0.8234`); assert a floor and a comparison.

## 8. Quality beyond tests

Tests are one layer of a **quality** system:

- **Static analysis**: linters and formatters (such as `ruff`) and type checkers (such as `mypy`) find errors without running the code and enforce consistent style, so reviews can focus on meaning. They are not installed in this course environment; see the packaging and tooling lesson of the Python track.
- **Code review** ([lesson 07](07_git_and_collaboration.md)) shares knowledge and catches design problems.
- **Continuous integration** ([lesson 09](09_ci_cd_and_devops.md)) runs all of this on every change.
- **Pre-commit hooks** run fast checks before a commit exists.
- **Observability and monitoring** in production find what tests could not predict.
- **Bug triage and postmortems** turn failures into new tests and process fixes; a good postmortem is blameless and ends with an action list.

## Visualize it

Where a bug is cheapest to find, and which test layer finds which kind of bug:

```mermaid
flowchart TD
    subgraph L["Cheap and early"]
        A["Type check and lint: typos, wrong types"]
        B["Unit tests: logic and edge cases"]
    end
    subgraph M["Middle"]
        C["Integration tests: schemas, config, wiring"]
        D["Data validation: bad inputs"]
    end
    subgraph H["Expensive and late"]
        E["End-to-end tests: user journeys"]
        F["Production monitoring: drift, load, the unexpected"]
    end
    A --> B --> C --> D --> E --> F
```

*Reading the diagram:* a bug found on the left costs minutes; the same bug found on the right can cost an outage. The strategy is to catch each class of problem at the leftmost layer able to catch it, and to keep the right-hand layers for what only they can see. A good suite is a series of nets with different mesh sizes.

## Common mistakes

- **Testing implementation details.** Asserting on private helpers or exact call order makes every refactor break tests. Assert on observable behaviour.
- **Chasing a coverage number.** 100% coverage with weak assertions gives false comfort. Use coverage to find untested code, and review assertion quality.
- **Over-mocking.** Tests that mock everything verify the mocks. Mock at the boundaries only and keep a few integration tests with the real parts.
- **Patching the wrong place.** `patch("lib.func")` does nothing if your module did `from lib import func`; patch the name where it is *used* (`patch("mymodule.func")`).
- **Flaky tests left in the suite.** Timing, shared state and the network cause random failures; people learn to ignore red. Fix, isolate or delete them promptly.
- **Comparing floats with `==`.** Use `pytest.approx` or `assert_allclose` with a sensible tolerance.
- **Unseeded randomness in tests.** A test that sometimes fails cannot be debugged. Seed everything or inject the random generator.
- **Only the happy path.** Bugs live at boundaries: empty input, one element, duplicates, negative numbers, `None`, huge values, equal values (as the constant-list bug showed).
- **Tests that depend on each other or on order.** Use fixtures to build fresh state for each test.
- **Skipping data tests in ML work.** The code can be perfect while the data silently changes. Validate data at the entrance of every pipeline.
- **Slow suites nobody runs.** Keep unit tests fast; run the slow ones in CI and mark them (`@pytest.mark.slow`).

## Interview corner

**Q1. What is the test pyramid and why is it shaped that way?**

<details><summary>Answer</summary>

It describes how many tests of each kind to have: many **unit tests** at the base (fast, precise, cheap), fewer **integration tests** in the middle (check components together), and few **end-to-end tests** at the top (realistic but slow, brittle and hard to diagnose). Each higher level costs more to write, run and debug, so you push each check down to the cheapest level that can catch the problem. The opposite, "ice-cream cone", shape gives slow feedback and flaky builds.
</details>

**Q2. Explain TDD. What are its benefits and limits?**

<details><summary>Answer</summary>

Red: write a failing test for a small behaviour. Green: write the simplest code that passes. Refactor: improve the code while the tests stay green. Benefits: testable design, fast feedback, tests that document intent, high confidence for refactoring. Limits: it needs discipline, it fits clear-input/output logic better than exploratory work or UI layout, and it can lead to tests tightly coupled to implementation if done badly.
</details>

**Q3. What is the difference between a mock, a stub and a fake? When is mocking a bad idea?**

<details><summary>Answer</summary>

A **stub** returns canned data; a **fake** is a simple working implementation (an in-memory database); a **mock** is a stub that also records how it was called, so you can assert on interactions. Mocking is a bad idea when it replaces the very behaviour you want to test, when it couples tests to internals (so refactors break them), or when everything is mocked and no test shows the real parts work together. Mock at boundaries such as the network, clock and randomness, and add integration tests.
</details>

**Q4. Does 100% code coverage mean the code is well tested?**

<details><summary>Answer</summary>

No. Coverage only shows that lines ran, not that the results were checked, nor that interesting inputs were tried. A test that calls a function without asserting reaches 100% line coverage; a function dividing by `len(xs)` can be "fully covered" yet crash on an empty list. Coverage is useful for finding untested code (low coverage is a warning), but it should not be a target. Branch coverage and mutation testing give stronger evidence.
</details>

**Q5. What is property-based testing, and when would you use it?**

<details><summary>Answer</summary>

Instead of fixed examples, you state a property that must hold for all valid inputs ("sorting twice equals sorting once", "decode(encode(x)) == x", "normalised values are within 0 and 1") and a library (Hypothesis in Python) generates many inputs, including edge cases, then **shrinks** a failing input to a minimal one. It is ideal for parsers, serialisers, algorithms and numeric code where invariants are clear, and it complements example-based tests.
</details>

**Q6. How do you test a machine learning pipeline when its output is probabilistic?**

<details><summary>Answer</summary>

Make what can be deterministic deterministic: seed generators and compare with tolerances. Test the pieces: data validation (schema, ranges, missing values), feature functions on tiny hand-made inputs, output shape and range invariants. Test quality with a fixed evaluation set and assert a *floor* and a comparison with a baseline rather than an exact metric. Add slice tests for fairness, train/serve consistency checks and monitoring in production for drift. For a stochastic algorithm, assert statistical properties over several seeds rather than one number.
</details>

**Q7. Situational: your CI build is red about one run in ten with no code change. What do you do?**

<details><summary>Answer</summary>

That is a **flaky test**, and it erodes trust in the whole suite. I would identify which test fails (re-run with logs, look for shared state, time, ordering, network, or unseeded randomness), reproduce it (run in a loop, or with random ordering), and fix the root cause (seed, fake the clock, isolate state, wait on a condition rather than a fixed sleep). If the fix is not quick, quarantine the test with a ticket so it does not block everyone, and track the flake rate as a team metric. I would not just re-run until green.
</details>

## Exercises

Run them in a scratch folder with `pytest`; each has a model answer.

### Exercise 1 — place the tests (easy)

Classify each as unit, integration or end-to-end: (a) `slugify("Hello World")` returns `"hello-world"`; (b) a script that loads a CSV into a temporary SQLite database and queries it; (c) a browser test that logs in, uploads a file and sees the dashboard; (d) a test that calls a function with a fake clock to check a token expires after 15 minutes.

<details><summary>Solution</summary>

(a) Unit. (b) Integration (code plus a real database). (c) End-to-end. (d) Unit (the clock is replaced by a fake, so it is fast and deterministic).
</details>

### Exercise 2 — write the missing test (easy)

`def median(xs): xs = sorted(xs); n = len(xs); return xs[n // 2] if n % 2 else (xs[n // 2 - 1] + xs[n // 2]) / 2`. Name four test cases that cover the interesting inputs.

<details><summary>Solution</summary>

Odd length (`[3, 1, 2]` gives `2`), even length (`[4, 1, 3, 2]` gives `2.5`), a single element (`[7]` gives `7`), duplicates/negatives (`[-1, -1, 5]` gives `-1`), and the empty list (the function raises `IndexError`; decide the intended behaviour, perhaps `ValueError`, and test it with `pytest.raises`). Also check that the input list is not modified (it is not, because `sorted` copies).
</details>

### Exercise 3 — TDD one step (medium)

Using red, green, refactor, write the first test and the minimal code for `is_valid_email(s)` that must require exactly one `@` and a dot in the domain part. Show the order of steps for two behaviours.

<details><summary>Solution</summary>

Red 1: `assert is_valid_email("a@b.co")` fails (function missing). Green 1: `return True`. Red 2: `assert not is_valid_email("ab.co")` fails. Green 2: `return s.count("@") == 1`. Red 3: `assert not is_valid_email("a@bco")`. Green 3: `local, _, domain = s.partition("@"); return s.count("@") == 1 and "." in domain`. Refactor: name the pieces, add cases for empty parts. The point is the order: a failing test first, the smallest code that passes, then tidy, never more code than the tests demand.
</details>

### Exercise 4 — fix the mock (medium)

`from lib import fetch` is at the top of `report.py`, whose function `make()` calls `fetch()`. A test does `patch("lib.fetch", return_value=1)`, but `make()` still calls the real `fetch`. Why, and what is the fix?

<details><summary>Solution</summary>

`from lib import fetch` copies the reference into `report`'s own namespace when `report` is imported, so replacing `lib.fetch` later does not affect `report.fetch`. Patch the name where it is looked up: `patch("report.fetch", return_value=1)`.
</details>

### Exercise 5 — tests for a data pipeline (hard)

A nightly job reads `orders.csv`, drops rows without `customer_id`, converts `amount` to euros using a rate, and writes a daily total per customer. List the tests you would write across the pyramid, including data tests, and say what you would mock.

<details><summary>Solution</summary>

Unit: the conversion function (rounding, zero, negative refunds), the aggregation on a tiny hand-made DataFrame (one customer, several customers, empty input). Data validation on input: required columns present, `amount` numeric, no duplicate order IDs, dates in range; fail the job with a clear message if not. Integration: run the whole job on a small fixture CSV into a temporary database and compare the output table; run it twice and check idempotency (totals do not double). Mock only the exchange-rate service (stub a fixed rate) and the clock; do not mock the CSV reader or pandas. Contract/shape: output schema and types. Monitoring in production: row counts and totals versus yesterday, with an alert on large deviations.
</details>

### Exercise 6 — a flaky ML test (hard)

`test_accuracy_above_90` trains a random forest without a seed on a random split and fails once in twenty runs. Give two causes and a better test design.

<details><summary>Solution</summary>

Causes: unseeded model and split (so each run sees different data and trees), and an absolute threshold close to the typical value, which random variation sometimes crosses. Better design: seed the split and the model so the test is deterministic; use a fixed, versioned evaluation set; assert against a *baseline plus margin* chosen with headroom (for example "at least 5 points above the majority class") rather than a tight absolute value; if randomness matters, average over several seeds and assert on the mean with a tolerance. Keep a slower statistical test for CI nightly runs, separate from fast unit tests.
</details>

## Recap

- Automated tests are a **safety net and living documentation**; good tests are fast, deterministic, independent, specific and about behaviour.
- The **test pyramid**: many unit, some integration, few end-to-end tests; push each check to the cheapest level that catches it; fix flaky tests promptly.
- **TDD** is red, green, refactor; a failing test first becomes a permanent regression test.
- Use **test doubles** at boundaries (network, clock, randomness); patch where the name is used; avoid over-mocking.
- **Coverage** shows untested code, not tested quality; prefer branch coverage and treat it as a flashlight, not a target.
- **Property-based tests** check invariants over many generated inputs and shrink failures.
- Data and ML code needs **data validation, seeds, tolerance checks, baseline gates and shape/contract checks**, plus production monitoring.
- Quality is layered: types and linters, tests, review, CI, monitoring and blameless postmortems.

## Go deeper

- [pytest documentation](https://docs.pytest.org/en/stable/) — fixtures, parametrisation, markers and plugins, from the official source.
- [Python — unittest.mock](https://docs.python.org/3/library/unittest.mock.html) — `patch`, `Mock`, `side_effect` and the "where to patch" explanation.
- [Hypothesis documentation](https://hypothesis.readthedocs.io/en/latest/) — property-based testing for Python, with strategies and shrinking.
- [Software Engineering at Google — Testing Overview](https://abseil.io/resources/swe-book/html/ch11.html) — chapter 11: test sizes, the pyramid idea and why tests matter at scale.
- [Martin Fowler — The Practical Test Pyramid](https://martinfowler.com/articles/practical-test-pyramid.html) — a detailed walk through test levels, with examples.
- [Martin Fowler — Test Double](https://martinfowler.com/bliki/TestDouble.html) — the vocabulary of dummies, stubs, spies, mocks and fakes.
- [Coverage.py documentation](https://coverage.readthedocs.io/en/latest/) — measuring line and branch coverage in Python.

**Next:** [lesson 09 — CI/CD and DevOps](09_ci_cd_and_devops.md).
