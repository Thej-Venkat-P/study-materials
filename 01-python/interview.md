# Python interview questions — from basics to internals

**01 · Python › Interview bank** · 62 questions · Level: Core · updated: 2026-11-12

**How to use this.** Read a question, then answer it **aloud** before you open the answer — as if an interviewer were waiting. For "what does this print?" questions, write your prediction down first; the surprise is where the learning is. Each answer ends with the lesson that teaches the topic: if your answer was shaky, revisit that lesson and run its examples. The questions go from easy to hard inside each group, and every behaviour shown here was checked on Python 3.14.

**Groups:** [Basics](#basics) (Q1–Q16) · [Intermediate](#intermediate) (Q17–Q33) · [Advanced](#advanced) (Q34–Q46) · [Data structures & performance](#data-structures--performance) (Q47–Q56) · [Practical / coding](#practical--coding) (Q57–Q62) · [Where to practise](#where-to-practise)

---

## Basics

**Q1. Is Python compiled or interpreted?**

<details><summary>Answer</summary>

Both, in two steps. CPython (the standard implementation) first **compiles** your source code to **bytecode** — compact instructions for a virtual machine — and then its **interpreter** loop executes that bytecode one instruction at a time. There is no separate build step that produces a machine-code executable, which is why Python is usually called interpreted.

The bytecode of imported modules is cached in `__pycache__/*.pyc` files, so the compile step is skipped next time if the source hasn't changed; you can look at bytecode with `import dis; dis.dis(some_function)`.

Lesson: [Basics · Getting started](01-basics/01_getting_started.ipynb)

</details>

**Q2. Is Python dynamically or statically typed? Strongly or weakly?**

<details><summary>Answer</summary>

**Dynamically and strongly typed.** Names have no type; *objects* do. The same name can be rebound to an `int` and later to a `str`, and types are checked only when an operation actually runs.

"Strong" means Python does not silently convert between unrelated types: `"3" + 4` raises `TypeError` instead of producing `"34"` or `7`. The few implicit conversions are deliberate and numeric (`1 + 2.5` gives `3.5`; `bool` is a subclass of `int`). Type hints (Q33) are optional and not enforced at run time.

Lesson: [Basics · Variables and types](01-basics/02_variables_and_types.ipynb)

</details>

**Q3. What does this print?**

```python
print(7 // 2, -7 // 2, 7 % 3, -7 % 3, 2 ** 3 ** 2, 6 / 3)
```

<details><summary>Answer</summary>

`3 -4 1 2 512 2.0`

- `//` is **floor** division: it rounds towards negative infinity, so `-7 // 2` is `-4` (not `-3` as in C, which truncates).
- `%` takes the sign of the divisor, so that `(a // b) * b + a % b == a` always holds: `-7 % 3` is `2`.
- `**` is right-associative: `2 ** 3 ** 2` is `2 ** 9`.
- `/` always returns a `float`, even when the division is exact.

Lesson: [Basics · Numbers and operators](01-basics/03_numbers_and_operators.ipynb)

</details>

**Q4. What does this print, and how should you compare floats?**

```python
print(0.1 + 0.2 == 0.3)
print(round(2.5), round(3.5), round(2.675, 2))
```

<details><summary>Answer</summary>

`False`, then `2 4 2.67`.

Floats are binary (IEEE 754 double precision). `0.1` has no exact binary form, so `0.1 + 0.2` is `0.30000000000000004`. Compare with a tolerance — `math.isclose(a, b)` — never with `==`. For money use integer cents or `decimal.Decimal("0.10")`; for exact ratios use `fractions.Fraction`.

`round` uses **round-half-to-even** ("banker's rounding"), so halves go to the even neighbour: `2.5 → 2`, `3.5 → 4`. And `2.675` is stored as slightly *less* than 2.675, so it rounds down to `2.67`.

Lesson: [Basics · Numbers and operators](01-basics/03_numbers_and_operators.ipynb)

</details>

**Q5. What does this print?**

```python
s = "python"
print(s[1:4], s[-2:], s[::-2], repr(s[10:]))
```

<details><summary>Answer</summary>

`yth on nhy ''`

Slices are **half-open**: `s[1:4]` takes indexes 1, 2, 3. Negative indexes count from the end (`s[-2:]` is the last two characters). A negative step walks backwards from the end: indexes 5, 3, 1 give `"nhy"`; `s[::-1]` reverses a string. A slice that runs past the end never raises — it just returns what exists (here `''`) — whereas *indexing* out of range (`s[10]`) raises `IndexError`.

Lesson: [Basics · Strings](01-basics/04_strings.ipynb)

</details>

**Q6. Which values are "falsy" in Python?**

<details><summary>Answer</summary>

`None`, `False`, zero of every numeric type (`0`, `0.0`, `0j`, `Decimal(0)`), and every empty container or sequence: `""`, `[]`, `()`, `{}`, `set()`, `range(0)`. Everything else is truthy — including `"0"`, `"False"` and `[0]`.

For your own classes, `bool(obj)` calls `__bool__`; if that is missing it uses `__len__` (zero length is falsy); if both are missing the object is truthy.

Idiom: `if not items:` to test for an empty list — but write `if value is None:` when `0` or `""` are legitimate values that must not be treated as "missing".

Lesson: [Basics · Conditionals](01-basics/05_conditionals.ipynb)

</details>

**Q7. What does this print?**

```python
print(0 or "default")
print([] and "never")
print(3 and 4)
print(None or 0)
```

<details><summary>Answer</summary>

`default`, `[]`, `4`, `0` — one per line.

`and` and `or` return **one of their operands**, not necessarily `True`/`False`. `x or y` returns `x` if `x` is truthy, otherwise `y`. `x and y` returns `x` if `x` is falsy, otherwise `y`. Both **short-circuit**: the right side is not evaluated when the left side already decides the result. Only `not` always returns a `bool`.

Pitfall: `port = user_port or 8080` also replaces a deliberate `0`. When only `None` means "missing", write `8080 if user_port is None else user_port`.

Lesson: [Basics · Conditionals](01-basics/05_conditionals.ipynb)

</details>

**Q8. What does this print? (`match` exists since Python 3.10.)**

```python
RED = "red"
colour = "green"
match colour:
    case RED:
        print("stop", RED)
```

<details><summary>Answer</summary>

`stop green`. A bare name in a `case` is a **capture pattern**: it matches *anything* and binds the subject to that name — so it overwrote `RED`. If such a case is not the last one, Python refuses to compile: `SyntaxError: name capture 'RED' makes remaining patterns unreachable`.

To compare against a constant, use a literal (`case "red":`), a dotted name (`case Colour.RED:` with an `Enum`), or a guard (`case c if c == RED:`). Use `case _:` as the deliberate catch-all.

Lesson: [Basics · Conditionals](01-basics/05_conditionals.ipynb)

</details>

**Q9. What does this print? When does a loop's `else` run?**

```python
for n in [3, 5, 7]:
    if n % 2 == 0:
        print("found an even number")
        break
else:
    print("no even number")
```

<details><summary>Answer</summary>

`no even number`. The `else` block of a `for` or `while` loop runs when the loop ends **without `break`** — the iterable was exhausted or the `while` condition became false. Read it as "no break". It fits search loops: `break` when found, handle "not found" in `else`, with no flag variable. Often `any(...)` or `next((x for x in xs if cond(x)), None)` expresses the same thing more directly.

Lesson: [Basics · Loops](01-basics/06_loops.ipynb)

</details>

**Q10. What does this print? What is the difference between `sort()` and `sorted()`?**

```python
nums = [3, 1, 2]
result = nums.sort()
print(result, nums)
```

<details><summary>Answer</summary>

`None [1, 2, 3]`. `list.sort()` sorts the list **in place** and returns `None` (Python's convention for methods that mutate). `sorted(iterable)` accepts any iterable — tuple, set, dict keys, generator — and returns a **new** list, leaving the input alone.

Both take `key=` and `reverse=`, run in O(n log n), and are **stable**: items with equal keys keep their original order. To sort by several fields, return a tuple from the key: `sorted(people, key=lambda p: (p.dept, -p.salary))`.

Lesson: [Basics · Lists](01-basics/07_lists.ipynb)

</details>

**Q11. List or tuple — when do you use each? And what does this print?**

```python
first, *middle, last = "hello"
print(first, middle, last)
```

<details><summary>Answer</summary>

`h ['e', 'l', 'l'] o` — the starred name collects "the rest", and it is **always a list**, whatever the source.

Use a **list** for a collection of similar items that grows, shrinks or gets reordered. Use a **tuple** for a fixed record whose positions mean something — a point `(x, y)`, a database row, several return values. Tuples are immutable, so they are hashable when their items are (usable as dict keys and set elements), and slightly smaller in memory. `a, b = b, a` swaps because the right side builds a tuple before anything is assigned.

Lesson: [Basics · Tuples and unpacking](01-basics/08_tuples_and_unpacking.ipynb)

</details>

**Q12. How do you count word occurrences with a plain dict? What is the difference between `d[k]`, `d.get(k)` and `d.setdefault(k, v)`?**

<details><summary>Answer</summary>

```python
counts = {}
for word in words:
    counts[word] = counts.get(word, 0) + 1
```

- `d[k]` raises `KeyError` if `k` is missing.
- `d.get(k, default)` returns `default` (or `None`) and does **not** insert anything.
- `d.setdefault(k, v)` inserts `k: v` if missing and returns the stored value — handy for grouping: `groups.setdefault(key, []).append(item)`.

In real code, `collections.Counter(words)` and `defaultdict(list)` do these jobs more clearly. Iterate with `for k, v in d.items():`, and never add or remove keys while iterating (`RuntimeError: dictionary changed size during iteration`). Dicts keep insertion order — a language guarantee since Python 3.7.

Lesson: [Basics · Dictionaries](01-basics/09_dictionaries.ipynb)

</details>

**Q13. What does this print?**

```python
print(type({}).__name__, {1, 2, 3} & {2, 3, 4}, {1, 2, 3} - {2, 3, 4}, {1, 2} ^ {2, 3})
print(list(dict.fromkeys([3, 1, 3, 2, 1])))
```

<details><summary>Answer</summary>

`dict {2, 3} {1} {1, 3}`, then `[3, 1, 2]`.

`{}` is an empty **dict**; an empty set is written `set()`. `&` is intersection, `|` union, `-` difference, `^` symmetric difference (in exactly one of the two). Sets have O(1) average membership tests but **no order**, so `list(set(items))` removes duplicates and loses the order; `list(dict.fromkeys(items))` removes duplicates and keeps the first-seen order, because dict keys are unique and ordered. `frozenset` is the immutable, hashable version of `set`.

Lesson: [Basics · Sets](01-basics/10_sets.ipynb)

</details>

**Q14. Explain `*args`, `**kwargs`, `/` and `*` in a signature. What does this print?**

```python
def f(a, /, b, *args, c, **kwargs):
    print(a, b, args, c, kwargs)

f(1, 2, 3, 4, c=5, d=6)
```

<details><summary>Answer</summary>

`1 2 (3, 4) 5 {'d': 6}`

- Parameters before `/` are **positional-only** (since 3.8): `a` cannot be passed by name. Here `f(a=1, b=2, c=3)` fails — `a=1` is swallowed by `**kwargs`, and Python reports `missing 1 required positional argument: 'a'`.
- `*args` collects extra positional arguments into a **tuple**; parameters after it (or after a bare `*`) are **keyword-only** — `c` must be passed as `c=…`.
- `**kwargs` collects extra keyword arguments into a **dict**.

Why bother: `/` lets you rename a parameter without breaking callers; keyword-only parameters make call sites readable (`sorted(xs, reverse=True)`). At a call site, `f(*seq, **mapping)` does the reverse: it unpacks into arguments.

Lesson: [Basics · Functions](01-basics/11_functions.ipynb)

</details>

**Q15. What does this print? In which order do `try`, `except`, `else` and `finally` run?**

```python
def f():
    try:
        print("try")
        return "from try"
    except ValueError:
        print("except")
    else:
        print("else")
    finally:
        print("finally")

print(f())
```

<details><summary>Answer</summary>

`try`, `finally`, `from try`. The `try` block runs first. If it raises, the first matching `except` runs; `else` runs only if the `try` block finished **without an exception and without `return`, `break` or `continue`** — here it returned, so `else` was skipped. `finally` always runs last: after the return value has been computed, before the function really returns.

A `return` inside `finally` would replace the pending value and silently discard any exception in flight; since Python 3.14 the compiler warns about it with a `SyntaxWarning` (PEP 765). For your own errors, subclass `Exception`, and use `raise AppError("…") from err` to keep the original cause in the traceback.

Lesson: [Basics · Errors and exceptions](01-basics/13_errors_and_exceptions.ipynb)

</details>

**Q16. What does `if __name__ == "__main__":` do? And why use a virtual environment?**

<details><summary>Answer</summary>

Every module has a `__name__`. When a file is run as the program (`python app.py` or `python -m pkg.app`) it is `"__main__"`; when the file is imported it is the module's import name. The guard therefore runs demo or command-line code only when the file is executed, not when another module imports its functions. (`multiprocessing` relies on it too — see Q42.)

A **virtual environment** (`python -m venv .venv`) is a folder with its own `site-packages`, so each project installs its own dependency versions without touching the system Python or other projects. Record what you installed (`requirements.txt` or `pyproject.toml`, see Q45) so the environment can be rebuilt.

Lesson: [Basics · Modules, packages and environments](01-basics/14_modules_packages_and_envs.ipynb)

</details>

---

## Intermediate

**Q17. What is the difference between `==` and `is`? What does this print?**

```python
a = [1, 2]
b = [1, 2]
c = a
print(a == b, a is b, a is c)
```

<details><summary>Answer</summary>

`True False True`. `==` compares **values** (it calls `__eq__`); `is` compares **identity** — whether both names refer to the very same object (`id(a) == id(b)`).

Use `is` only for singletons: `x is None`, `x is not None`, and sentinel objects. A custom `__eq__` can make `x == None` lie; `is None` cannot. Whether two equal numbers or strings are the same object is an implementation detail (CPython caches the integers −5 to 256 and interns some strings), so never use `is` to compare them — the compiler even warns about `x is "text"` with a `SyntaxWarning`.

Lesson: [Intermediate · References, mutability and copying](02-intermediate/01_references_mutability_copying.ipynb)

</details>

**Q18. Is Python pass-by-value or pass-by-reference? What does this print?**

```python
def modify(items):
    items.append(4)   # mutates the object the caller also sees
    items = [0]       # rebinds the local name only

nums = [1, 2, 3]
modify(nums)
print(nums)
```

<details><summary>Answer</summary>

`[1, 2, 3, 4]`. Neither, strictly: Python passes **object references** ("call by sharing"). The parameter becomes a new name bound to the *same object* as the argument. Mutating that object (`append`) is visible to the caller; **rebinding** the parameter (`items = [0]`) only changes which object the local name points to, and the caller never sees it.

So a function cannot replace the caller's variable, and with immutable arguments (ints, strings, tuples) it cannot change the caller's object at all — return a new value instead.

Lesson: [Intermediate · References, mutability and copying](02-intermediate/01_references_mutability_copying.ipynb)

</details>

**Q19. What does this print? How do you fix it?**

```python
def add(item, bucket=[]):
    bucket.append(item)
    return bucket

print(add(1), add(2))
```

<details><summary>Answer</summary>

`[1, 2] [1, 2]`. Default values are evaluated **once**, when `def` runs, and stored on the function (`add.__defaults__`). Every call that omits `bucket` gets the *same* list, so state leaks between calls; both calls return that one list, which holds `[1, 2]` by the time `print` shows it.

Fix with a `None` sentinel:

```python
def add(item, bucket=None):
    if bucket is None:
        bucket = []
    bucket.append(item)
    return bucket
```

The same trap applies to `{}` and `set()` defaults; `@dataclass` refuses a mutable default and asks for `field(default_factory=list)`.

Lesson: [Intermediate · References, mutability and copying](02-intermediate/01_references_mutability_copying.ipynb)

</details>

**Q20. Shallow vs deep copy — what does this print?**

```python
import copy

grid = [[0] * 3] * 3
grid[0][0] = 1
print(grid)

orig = [[1, 2], [3]]
shallow = copy.copy(orig)
deep = copy.deepcopy(orig)
orig[0].append(99)
print(shallow, deep)
```

<details><summary>Answer</summary>

`[[1, 0, 0], [1, 0, 0], [1, 0, 0]]`, then `[[1, 2, 99], [3]] [[1, 2], [3]]`.

`* 3` on the outer list repeats a **reference** to the same inner list, so all three rows are one object. Build independent rows with `[[0] * 3 for _ in range(3)]`.

A **shallow** copy (`copy.copy`, `lst[:]`, `list(lst)`, `d.copy()`) makes a new outer container that still shares its inner objects, so mutating `orig[0]` shows through. A **deep** copy (`copy.deepcopy`) recursively copies the inner objects too (and handles cycles). Deep copies are slower and copy everything — use them only when nested data must be fully independent.

Lesson: [Intermediate · References, mutability and copying](02-intermediate/01_references_mutability_copying.ipynb)

</details>

**Q21. List comprehension, generator expression, or `map`/`filter` — which and when?**

<details><summary>Answer</summary>

```python
squares = [x * x for x in nums if x > 0]       # list, built now
total = sum(x * x for x in nums if x > 0)      # generator expression: lazy, O(1) memory
by_id = {u.id: u for u in users}                # dict comprehension
names = list(map(str.title, raw_names))         # map with an existing function
```

A **list comprehension** builds the whole list eagerly — use it when you need the list. A **generator expression** produces items one at a time — pass it straight to `sum`, `any`, `max` or `"".join` when you only iterate once. `map` and `filter` return lazy iterators; they read well with an existing function, but once you need a `lambda`, a comprehension is clearer. Comprehension variables are local to the comprehension. Avoid comprehensions used only for side effects, and more than two nested `for`s.

Lesson: [Intermediate · Comprehensions and functional tools](02-intermediate/02_comprehensions_and_functional_tools.ipynb)

</details>

**Q22. Why does this raise an error, and what does LEGB mean?**

```python
count = 0

def increment():
    count += 1

increment()
```

<details><summary>Answer</summary>

`UnboundLocalError: cannot access local variable 'count' where it is not associated with a value`.

Python decides at compile time that any name **assigned** anywhere in a function body is local to that function — for the whole body. `count += 1` must read the local `count` before it has a value. Names are looked up in **LEGB** order: Local, Enclosing function, Global (module), Built-in.

Fixes: declare `global count` (module variable) or `nonlocal count` (a variable of the enclosing function). Usually better: pass the value in and return the new value, or keep the state in an object.

Lesson: [Intermediate · Scope and closures](02-intermediate/03_scope_and_closures.ipynb)

</details>

**Q23. What does this print? (The late-binding closure trap.)**

```python
funcs = [lambda: i for i in range(3)]
print([f() for f in funcs])
```

<details><summary>Answer</summary>

`[2, 2, 2]`. A closure captures the **variable**, not its value at creation time; the variable is looked up when the function is *called*. All three lambdas share the same `i`, which is `2` when they finally run.

Fixes: bind the current value as a default argument, `lambda i=i: i` (defaults are evaluated at definition) → `[0, 1, 2]`; or use a factory function `make(i)` that returns the lambda; or `functools.partial`. The same bug appears when creating callbacks in a loop.

Lesson: [Intermediate · Scope and closures](02-intermediate/03_scope_and_closures.ipynb)

</details>

**Q24. What does this print? Class attributes vs instance attributes.**

```python
class Dog:
    tricks = []

    def __init__(self, name):
        self.name = name

    def add_trick(self, trick):
        self.tricks.append(trick)

rex, fido = Dog("Rex"), Dog("Fido")
rex.add_trick("sit")
print(fido.tricks)
```

<details><summary>Answer</summary>

`['sit']`. `tricks` is defined in the class body, so it is a **class attribute**: one list shared by every instance. `self.tricks` looks in the instance first, finds nothing, falls back to the class, and `append` mutates the shared list. (Assigning `self.tricks = [...]` would instead create an instance attribute that shadows the class one.)

Fix: create per-instance mutable state in `__init__` — `self.tricks = []`. Class attributes are right for constants and for data that genuinely belongs to the class (a registry, a counter changed via `Dog.count += 1`).

Lesson: [Intermediate · Classes and objects](02-intermediate/04_oop_classes_and_objects.ipynb)

</details>

**Q25. `@classmethod` vs `@staticmethod` — and what do `_x` and `__x` mean?**

<details><summary>Answer</summary>

```python
class Date:
    def __init__(self, y, m, d): ...
    @classmethod
    def from_iso(cls, text):          # receives the class
        return cls(*map(int, text.split("-")))
    @staticmethod
    def is_leap(year):                # receives nothing
        return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
```

A normal method receives the instance (`self`). A **classmethod** receives the class (`cls`) — ideal for alternative constructors, and `cls(...)` builds the right subclass when called on one. A **staticmethod** receives neither; it is a plain function kept in the class's namespace because it belongs there logically.

`_x` means "internal" by convention only — nothing is enforced. `__x` (two leading underscores) triggers **name mangling** to `_ClassName__x`, which avoids accidental clashes with subclass attributes; it is not real privacy. `__x__` names are reserved for the language's special methods.

Lesson: [Intermediate · Classes and objects](02-intermediate/04_oop_classes_and_objects.ipynb)

</details>

**Q26. What does this print? How does `super()` work with multiple inheritance?**

```python
class A:
    def hello(self): return "A"
class B(A):
    def hello(self): return "B>" + super().hello()
class C(A):
    def hello(self): return "C>" + super().hello()
class D(B, C):
    def hello(self): return "D>" + super().hello()

print(D().hello())
print([k.__name__ for k in D.__mro__])
```

<details><summary>Answer</summary>

`D>B>C>A`, then `['D', 'B', 'C', 'A', 'object']`.

`super()` does not mean "my parent"; it means "the **next class in the MRO** (method resolution order) of the object's type". Python builds the MRO with the **C3 linearisation**: every class appears before its parents, the order of the bases in `class D(B, C)` is kept, and each class appears once. So `B`'s `super()` goes to `C`, not to `A`, and `A` runs exactly once — the "diamond" is resolved. This only works if every class in the chain calls `super()` (cooperative inheritance).

Lesson: [Intermediate · Inheritance and composition](02-intermediate/05_oop_inheritance_and_composition.ipynb)

</details>

**Q27. Inheritance or composition? And what is the difference between an ABC and a `Protocol`?**

<details><summary>Answer</summary>

**Inheritance** models "is-a" and shares implementation, but couples the subclass to its parent's internals. **Composition** models "has-a": an object holds collaborators and delegates to them, so parts can be swapped (a fake storage in tests) without a class hierarchy. Prefer composition unless the subclass truly can stand in everywhere the parent is used.

An **abstract base class** (`abc.ABC` with `@abstractmethod`) is *nominal*: implementers must inherit from it, and instantiating a subclass that misses an abstract method raises `TypeError`. A **`typing.Protocol`** is *structural* ("static duck typing"): any class with the right methods satisfies it for a type checker, with no inheritance. `@runtime_checkable` allows `isinstance` checks, but they only test that the methods exist.

Lesson: [Intermediate · Inheritance and composition](02-intermediate/05_oop_inheritance_and_composition.ipynb)

</details>

**Q28. `__repr__` vs `__str__` — and why does this class become unhashable?**

```python
class P:
    def __init__(self, x): self.x = x
    def __eq__(self, other): return isinstance(other, P) and self.x == other.x

print(P(1) == P(1), P.__hash__)
{P(1)}
```

<details><summary>Answer</summary>

It prints `True None`, then the set raises `TypeError: cannot use 'P' as a set element (unhashable type: 'P')` (Python 3.14 wording). Defining `__eq__` without `__hash__` sets `__hash__` to `None`, because the default identity hash would break the rule **equal objects must have equal hashes**. Fix: `def __hash__(self): return hash(self.x)` — and hash only fields that never change. Return `NotImplemented` from `__eq__` for types you don't handle.

`__repr__` is the unambiguous, developer-facing form (ideally code that recreates the object: `P(x=1)`); the REPL, containers and debuggers use it. `__str__` is the readable, user-facing form used by `print`, `str()` and f-strings; it falls back to `__repr__`. Always write `__repr__` first.

Lesson: [Intermediate · The Python data model](02-intermediate/06_python_data_model.ipynb)

</details>

**Q29. Dict, `NamedTuple`, `@dataclass` or a plain class — how do you choose?**

<details><summary>Answer</summary>

```python
from dataclasses import dataclass, field

@dataclass
class Order:
    id: int
    items: list[str] = field(default_factory=list)

print(Order(1), Order(1) == Order(1))   # Order(id=1, items=[]) True
```

- **dict**: free-form or JSON-like data whose keys are not known in advance.
- **`typing.NamedTuple`**: a small immutable record that should also behave as a tuple (unpacking, hashing, sorting) — e.g. return values.
- **`@dataclass`**: a record with named, typed fields; it writes `__init__`, `__repr__` and `__eq__` for you. Options: `frozen=True` (immutable and hashable), `order=True`, `slots=True` and `kw_only=True` (both 3.10+). A mutable default needs `default_factory`.
- **Plain class**: when behaviour and invariants matter more than fields — validation in methods, a custom constructor. Use `Enum` for a fixed set of choices.

Lesson: [Intermediate · Dataclasses, enums and named tuples](02-intermediate/07_dataclasses_enums_namedtuples.ipynb)

</details>

**Q30. Iterable vs iterator — what does this print?**

```python
squares = (x * x for x in range(4))
print(sum(squares), sum(squares))

it = iter([1, 2, 3])
print(next(it), list(it), list(it))
```

<details><summary>Answer</summary>

`14 0`, then `1 [2, 3] []`.

An **iterable** has `__iter__`, which returns a *new* iterator each time — lists, strings, dicts and ranges can be looped over again and again. An **iterator** has `__next__` (and an `__iter__` that returns itself): it remembers its position, raises `StopIteration` at the end, and stays exhausted. Generators, `map`, `zip` and file objects are iterators, so a second pass sees nothing. A `for` loop calls `iter(obj)` once, then `next()` until `StopIteration`. If two consumers need the data, materialise it with `list(...)`.

Lesson: [Intermediate · Iterators and the iteration protocol](02-intermediate/08_iterators_and_iteration_protocol.ipynb)

</details>

**Q31. What does this print? `match` vs `search`, greedy vs lazy.**

```python
import re
text = "<b>bold</b> and <i>italic</i>"
print(re.match(r"and", text), re.search(r"and", text).start())
print(re.findall(r"<.*>", text))
print(re.findall(r"<.*?>", text))
```

<details><summary>Answer</summary>

`None 12`, then `['<b>bold</b> and <i>italic</i>']`, then `['<b>', '</b>', '<i>', '</i>']`.

`re.match` only matches at the **start** of the string; `re.search` scans for the first match anywhere; `re.fullmatch` must match the **whole** string (the right choice for validation). Quantifiers are **greedy**: `.*` grabs as much as possible, so the first pattern runs from the first `<` to the last `>`. Adding `?` makes them **lazy** (`.*?` takes as little as possible). Write patterns as raw strings (`r"\d+"`), and prefer string methods (`in`, `startswith`, `split`) or a real parser (HTML, JSON) when no pattern is needed.

Lesson: [Intermediate · Strings, text and regular expressions](02-intermediate/09_strings_text_and_regex.ipynb)

</details>

**Q32. How do you test a function with pytest? What are fixtures and `parametrize` for?**

<details><summary>Answer</summary>

```python
import pytest
from shop import total

@pytest.mark.parametrize("prices, expected", [([], 0), ([5], 5), ([1, 2, 3], 6)])
def test_total(prices, expected):
    assert total(prices) == expected

def test_total_rejects_negative_prices():
    with pytest.raises(ValueError):
        total([-1])
```

pytest finds `test_*.py` files and `test_*` functions and uses plain `assert` with detailed failure messages. **`parametrize`** runs one test over a table of cases. A **fixture** (`@pytest.fixture`) supplies fresh set-up to each test that names it as a parameter — sample objects, a temporary folder (the built-in `tmp_path`), a database. Cover normal cases, boundaries (empty, one item) and error paths. To investigate a failure, drop into the debugger with `breakpoint()` instead of scattering `print`s.

Lesson: [Intermediate · Testing and debugging](02-intermediate/11_testing_and_debugging.ipynb)

</details>

**Q33. Are type hints enforced? What does this print?**

```python
def double(n: int) -> int:
    return n * 2

print(double("ab"))
```

<details><summary>Answer</summary>

`abab`. Python does **not** check hints at run time; they are stored as metadata (`double.__annotations__`) and otherwise ignored. They pay off through **static checkers** (mypy, pyright) and editors, which would flag this call before the program runs, and through libraries that read hints deliberately (dataclasses, validation libraries).

Modern syntax: built-in generics such as `list[int]` (3.9), `int | None` (3.10), type parameters `def first[T](xs: list[T]) -> T` (PEP 695, 3.12). Since Python 3.14 annotations are evaluated **lazily** (PEP 649), so a hint can name a class defined later in the file without quotes.

Lesson: [Intermediate · Type hints](02-intermediate/12_type_hints.ipynb)

</details>

---

## Advanced

**Q34. What does this print? When would you use a generator instead of a list?**

```python
def gen():
    print("start")
    yield 1
    print("middle")
    yield 2

g = gen()
print("created")
print(next(g))
print(next(g))
```

<details><summary>Answer</summary>

`created`, `start`, `1`, `middle`, `2`. Calling a generator function runs **none** of its body; it returns a generator object. Each `next()` resumes the body until the next `yield`, hands out that value and pauses with all local variables intact; when the body ends, `next()` raises `StopIteration`.

Use a generator when the data is large or infinite, when you pass over it once, when you build a pipeline of stages (read → parse → filter), or when you may stop early — memory stays O(1) instead of O(n). Use a list when you need `len()`, indexing, sorting or several passes.

Lesson: [Advanced · Generators](03-advanced/01_generators.ipynb)

</details>

**Q35. What is a decorator? Write one that times a function.**

<details><summary>Answer</summary>

```python
import functools
import time

def timed(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        start = time.perf_counter()
        try:
            return func(*args, **kwargs)
        finally:
            print(f"{func.__name__} took {time.perf_counter() - start:.3f} s")
    return wrapper
```

A decorator is a callable that takes a function and returns a replacement, usually a **closure** that wraps the original. Writing `@timed` above `def f` is exactly `f = timed(f)`, executed once when the `def` runs (at import time), not on every call. `*args, **kwargs` let the wrapper accept any signature. `functools.wraps` copies `__name__`, `__doc__`, `__qualname__` and friends onto the wrapper and sets `__wrapped__`, so logs, debuggers and `help()` still see the original function.

Lesson: [Advanced · Decorators](03-advanced/02_decorators.ipynb)

</details>

**Q36. What does this print? (Decorators with arguments, stacked.)**

```python
def tag(name):
    def deco(func):
        def wrapper():
            return f"<{name}>{func()}</{name}>"
        return wrapper
    return deco

@tag("b")
@tag("i")
def hello():
    return "hi"

print(hello())
```

<details><summary>Answer</summary>

`<b><i>hi</i></b>`. A decorator *with arguments* is a **factory**: `tag("b")` returns the real decorator, which returns the wrapper — hence three nested functions. Stacked decorators are **applied bottom-up** (the one nearest the `def` first): `hello = tag("b")(tag("i")(hello))`. At call time the **outermost** wrapper runs first and calls inward, so `<b>` ends up on the outside.

Lesson: [Advanced · Decorators](03-advanced/02_decorators.ipynb)

</details>

**Q37. What happens, step by step, in `with EXPR as x:`? How do you write your own context manager?**

<details><summary>Answer</summary>

Python evaluates `EXPR`, calls its `__enter__()` and binds the return value to `x`, runs the body, then **always** calls `__exit__(exc_type, exc, tb)` — with three `None`s on success, or the exception's details on error. If `__exit__` returns a truthy value the exception is **suppressed**; otherwise it propagates. That guarantees clean-up: files closed, locks released, transactions committed or rolled back.

```python
from contextlib import contextmanager
import time

@contextmanager
def timer(label):
    start = time.perf_counter()
    try:
        yield                      # the body of the with-block runs here
    finally:
        print(f"{label}: {time.perf_counter() - start:.3f} s")
```

With `@contextmanager`, code before `yield` is the set-up and code after it the clean-up; the `try`/`finally` makes the clean-up run even when the body raises. `contextlib.suppress` and `ExitStack` (a variable number of managers) cover the common extras.

Lesson: [Advanced · Context managers](03-advanced/03_context_managers.ipynb)

</details>

**Q38. `functools.cache` vs `functools.lru_cache` — and what can go wrong?**

<details><summary>Answer</summary>

Both **memoise**: they store results keyed by the call's arguments and return the stored result for a repeated call. `lru_cache(maxsize=128)` keeps at most `maxsize` results and evicts the **least recently used**; `cache` (3.9+) is `lru_cache(maxsize=None)` — unbounded and slightly faster. `fib.cache_info()` and `fib.cache_clear()` inspect and reset them. With `@cache`, a naive recursive Fibonacci drops from exponential to linear time.

Caveats: every argument must be **hashable** (passing a list raises `TypeError: unhashable type: 'list'`); the function should be **pure** (same input, same output, no side effects); an unbounded cache can grow without limit; and on a method the cache keeps every `self` alive — consider `functools.cached_property` for per-instance values.

Lesson: [Advanced · functools and itertools](03-advanced/04_functools_and_itertools.ipynb)

</details>

**Q39. `__new__` vs `__init__` — and what is a metaclass?**

<details><summary>Answer</summary>

`__new__(cls, ...)` **creates** and returns the instance; `__init__(self, ...)` **initialises** the instance that `__new__` returned and must return `None`. You rarely override `__new__` — mainly to subclass immutable types (`int`, `str`, `tuple`), whose value is fixed at creation, or to control instance creation (caching, singletons).

Classes are objects too, and the class of a class is its **metaclass** — `type` by default. `type("A", (Base,), {"x": 1})` builds a class exactly as a `class` statement does. A custom metaclass customises *class creation* (registering, validating or adding attributes); the standard library uses them for `abc.ABCMeta` and `enum.EnumType`. For most needs — registering subclasses, checking their attributes — `__init_subclass__` or a class decorator is simpler, and avoids metaclass conflicts when combining base classes.

Lesson: [Advanced · Metaclasses and class creation](03-advanced/06_metaclasses_and_class_creation.ipynb)

</details>

**Q40. How does CPython manage memory? What does `__slots__` change?**

<details><summary>Answer</summary>

Mainly by **reference counting**: each object counts the references to it and is freed the moment the count drops to zero. Reference counting cannot free **cycles** (`a.other = b; b.other = a`), so a **cyclic garbage collector** (the `gc` module) periodically finds groups of objects reachable only from each other and frees them. `del x` deletes a *name*, not the object. "Leaks" in Python are usually references you keep: growing module-level lists or caches, an unbounded `lru_cache`, closures holding large objects. `tracemalloc` shows where memory is allocated.

`__slots__ = ("x", "y")` replaces each instance's `__dict__` with fixed storage for those attributes: much less memory per instance (it matters for millions of small objects) and slightly faster attribute access, at the cost of not being able to add other attributes.

Lesson: [Advanced · Memory and performance](03-advanced/07_memory_and_performance.ipynb)

</details>

**Q41. A Python program is too slow. How do you approach it?**

<details><summary>Answer</summary>

1. **Measure first** on realistic input — intuition about hot spots is often wrong. Profile the whole run with `python -m cProfile -s cumtime app.py`; time small alternatives with `timeit`.
2. **Fix the algorithm and data structure** first — the biggest wins: membership tests on a list → a `set`; an O(n²) nested loop → a dict lookup or sorting; repeated work → caching or moving it out of the loop.
3. **Push work into C**: built-ins (`sum`, `sorted`, `str.join`, `collections`) and libraries such as NumPy.
4. **Concurrency** only when the profile says you are waiting: threads or asyncio for I/O, processes for CPU-bound work.
5. Micro-optimisations last, and **re-measure** after every change.

Lesson: [Advanced · Memory and performance](03-advanced/07_memory_and_performance.ipynb)

</details>

**Q42. What is the GIL? Threads, processes or asyncio — how do you choose?**

<details><summary>Answer</summary>

The **Global Interpreter Lock** is a mutex in the standard CPython build that lets only one thread execute Python bytecode at a time; it protects reference counts and interpreter internals. So threads give **no speed-up for CPU-bound pure-Python code**, but they do help **I/O-bound** code, because a thread waiting on I/O (and many C extensions, such as NumPy, while they compute) releases the GIL.

- I/O-bound, moderate number of tasks → threads (`ThreadPoolExecutor`).
- I/O-bound, thousands of concurrent waits → `asyncio`.
- CPU-bound → processes (`ProcessPoolExecutor`, `multiprocessing`) or vectorised C code. Child processes import the main module, so guard the start-up code with `if __name__ == "__main__":`.

**Free-threaded Python** (as of November 2026): PEP 703 made the GIL optional in a separate build (experimental in 3.13); PEP 779 made that build officially supported in 3.14, but it is still optional and not the default. `sys._is_gil_enabled()` tells you which you are running.

Lesson: [Advanced · Concurrency: threads, processes and the GIL](03-advanced/08_concurrency_threads_processes_gil.ipynb)

</details>

**Q43. Is `counter += 1` thread-safe? How do you make shared updates safe?**

<details><summary>Answer</summary>

No. `counter += 1` is a **read**, an **add** and a **write** — several bytecode steps. If another thread runs between the read and the write, one update is lost: a **race condition**. The GIL only makes the bug rarer, which hides it; on a free-threaded build it shows up readily.

```python
import threading
lock = threading.Lock()

def work():
    global counter
    for _ in range(100_000):
        with lock:              # only one thread at a time in here
            counter += 1
```

Better still, avoid shared mutable state: let each worker return its own result and combine the results at the end, or send work and results through a `queue.Queue`. When you need several locks, always acquire them in the same order to avoid **deadlock**.

Lesson: [Advanced · Concurrency: threads, processes and the GIL](03-advanced/08_concurrency_threads_processes_gil.ipynb)

</details>

**Q44. What does this print, roughly how long does it take — and what changes with `time.sleep(1)` instead of `await asyncio.sleep(1)`?**

```python
import asyncio, time

async def job(n):
    await asyncio.sleep(1)
    return n

async def main():
    start = time.perf_counter()
    results = await asyncio.gather(job(1), job(2), job(3))
    print(results, round(time.perf_counter() - start))

asyncio.run(main())
```

<details><summary>Answer</summary>

`[1, 2, 3] 1` — about one second, not three. The **event loop** runs on one thread: a coroutine runs until it `await`s something not ready yet, and the loop then runs another one, so the three waits overlap. `gather` returns results in argument order.

With `time.sleep(1)` the coroutine **blocks the whole loop**: nothing else can run, and the total becomes about 3 s. Never call blocking functions inside coroutines — use async libraries, or move the call to a thread with `await asyncio.to_thread(blocking_fn)`. For new code, `asyncio.TaskGroup` (3.11+) is the structured alternative to `gather`: if one task fails, the others are cancelled and the errors are raised together as an `ExceptionGroup`; `asyncio.timeout()` (3.11+) adds deadlines.

Lesson: [Advanced · asyncio](03-advanced/09_asyncio.ipynb)

</details>

**Q45. `requirements.txt`, `pyproject.toml` and a lock file — what is each for?**

<details><summary>Answer</summary>

- **`pyproject.toml`** is the standard project file: metadata (name, version, Python requirement), the **direct** dependencies with version ranges, the build backend, and settings for tools such as ruff, mypy and pytest.
- **`requirements.txt`** is a plain list of packages for `pip install -r`; often a frozen list of exact versions of one environment.
- A **lock file** (for example `uv.lock` or `poetry.lock`) records the exact resolved version of **every** package, including transitive dependencies, often with hashes, so every machine installs the identical set.

Libraries declare ranges (so they combine with other packages); applications deploy from a lock (so builds are reproducible). During development, an **editable install** (`pip install -e .`) makes the environment import your working copy. As of November 2026, pip + venv is the built-in baseline, and uv and Poetry are common all-in-one managers.

Lesson: [Advanced · Packaging and tooling](03-advanced/10_packaging_and_tooling.ipynb)

</details>

**Q46. What does this print?**

```python
t = ([1, 2], 3)
try:
    t[0] += [9]
except TypeError as e:
    print("TypeError:", e)
print(t)
```

<details><summary>Answer</summary>

`TypeError: 'tuple' object does not support item assignment`, then `([1, 2, 9], 3)` — it raised **and** the list changed.

`t[0] += [9]` runs in two steps: `t[0] = t[0].__iadd__([9])`. For a list, `__iadd__` extends the list **in place** (that succeeds) and returns it; then storing the result back into the tuple's slot fails. Lessons: augmented assignment on a mutable object mutates it; and `t[0].extend([9])` does the intended thing with no error.

Lesson: [Advanced · Pythonic idioms and gotchas](03-advanced/11_pythonic_idioms_and_gotchas.ipynb)

</details>

---

## Data structures & performance

**Q47. What do the common operations on `list`, `dict`, `set` and `deque` cost?**

<details><summary>Answer</summary>

| Operation | Cost |
|---|---|
| `lst[i]`, `lst[i] = x`, `len(lst)` | O(1) |
| `lst.append(x)`, `lst.pop()` | O(1) amortised |
| `lst.insert(0, x)`, `lst.pop(0)`, `del lst[i]` | O(n) — items shift |
| `x in lst`, `lst.index(x)`, `lst.count(x)` | O(n) — linear scan |
| `lst[a:b]` | O(b − a) — copies |
| `x in s`, `s.add(x)`, `d[k]`, `d[k] = v`, `k in d` | O(1) average, O(n) worst case |
| `deque.append/appendleft/pop/popleft` | O(1) |
| `sorted(lst)`, `lst.sort()` | O(n log n) |

The classic fix: membership tests inside a loop over a list. Convert the list to a set **once**, and n tests on m items fall from O(n·m) to O(n + m).

Lesson: [Data structures · Big-O for Python built-ins](04-data-structures/01_big_o_for_python_builtins.ipynb)

</details>

**Q48. How is a Python list implemented, and why is `append` O(1) amortised?**

<details><summary>Answer</summary>

A list is a **dynamic array of references**: one contiguous block of pointers to objects that live elsewhere in memory. Indexing is O(1) because the address of slot *i* is computed directly. The block has spare **capacity**: when it is full, CPython allocates a larger block — about 1.125 × the new size plus a few slots — and copies the references across. Because capacity grows geometrically, the total copying over n appends is proportional to n, so each append costs O(1) **amortised** (occasionally expensive, cheap on average). Inserting or popping at the front shifts every reference: O(n). You can watch the reallocations: `sys.getsizeof(lst)` changes only at the jumps.

Lesson: [Data structures · List internals](04-data-structures/02_list_internals.ipynb)

</details>

**Q49. What does this print? Is `a += b` the same as `a = a + b` for lists?**

```python
a = [1, 2]
alias = a
a += [3]
print(alias)
a = a + [4]
print(alias, a)
```

<details><summary>Answer</summary>

`[1, 2, 3]`, then `[1, 2, 3] [1, 2, 3, 4]`. They differ.

`a += b` calls `list.__iadd__`, which **extends the same list in place** — every alias sees the change, and it costs O(len(b)). It also accepts any iterable (`a += "xy"` appends `'x'` and `'y'`). `a = a + b` builds a **new** list (O(len(a) + len(b))) and rebinds `a`; the alias keeps the old list. In a loop, `a = a + [x]` is therefore O(n²) overall, while `a.append(x)` or `a += [x]` is O(n).

Lesson: [Data structures · List internals](04-data-structures/02_list_internals.ipynb)

</details>

**Q50. How does a dict work internally? What is its worst case?**

<details><summary>Answer</summary>

A dict is a **hash table with open addressing**. `hash(key)` chooses a slot; if that slot holds a different key, CPython probes further slots in a pseudo-random sequence derived from the full hash until it finds the key or an empty slot. A candidate is compared by hash first, then identity, then `==`. CPython's layout is **compact**: a small index table pointing into a dense array of entries kept in insertion order, which saves memory and makes iteration ordered (guaranteed by the language since 3.7). The table is enlarged when it is about **two-thirds** full, so probe sequences stay short and lookups are O(1) **on average**.

The worst case is O(n) per lookup, when many keys collide. String hashes are randomised per process (see `PYTHONHASHSEED`) to make deliberate collision attacks impractical. Sets use a similar table but without the dense entry array — which is why sets are not ordered.

Lesson: [Data structures · Dict and set internals](04-data-structures/03_dict_and_set_internals.ipynb)

</details>

**Q51. What does this print? What makes an object usable as a dict key?**

```python
print({1: "a", 1.0: "b", True: "c"})
```

<details><summary>Answer</summary>

`{1: 'c'}`. `1 == 1.0 == True` and the three hash equally, so they are the **same key**: the first key object is kept and its value is overwritten twice.

A key must be **hashable**: it has a `__hash__` that never changes while the object lives and agrees with `__eq__` (`a == b` implies `hash(a) == hash(b)`). Immutable built-ins are hashable — numbers, strings, `frozenset`, and tuples whose items are hashable. Lists, dicts and sets are not: mutating one would change its hash and strand it in the wrong slot. `{[1, 2]: "x"}` raises `TypeError: cannot use 'list' as a dict key (unhashable type: 'list')` (3.14 wording); use `tuple(lst)` or `frozenset(s)` as the key instead.

Lesson: [Data structures · Dict and set internals](04-data-structures/03_dict_and_set_internals.ipynb)

</details>

**Q52. `list`, `collections.deque` or `queue.Queue` — which do you use for a queue?**

<details><summary>Answer</summary>

- **`list`** is a fine **stack** (`append`/`pop` at the end, O(1)), but a poor queue: `pop(0)` shifts every item, O(n).
- **`deque`** is a doubly linked list of fixed-size blocks: O(1) `append`, `appendleft`, `pop` and `popleft`. Use it for FIFO queues and BFS. `deque(maxlen=k)` keeps only the last k items (history, sliding windows). Indexing into the middle is O(n).
- **`queue.Queue`** is for handing work **between threads**: thread-safe, `get()` blocks until an item arrives (optionally with a timeout), `maxsize` gives back-pressure, and `task_done()`/`join()` track completion. Its locking costs time, so use `deque` in single-threaded code. `asyncio.Queue` is the equivalent for coroutines (it is not thread-safe).

Lesson: [Data structures · Stacks, queues and thread-safe queues](04-data-structures/08_stacks_queues_and_thread_safe_queues.ipynb)

</details>

**Q53. Why does the second push raise an error? How do you build a priority queue with `heapq`?**

```python
import heapq
h = []
heapq.heappush(h, (1, {"job": "a"}))
heapq.heappush(h, (1, {"job": "b"}))
```

<details><summary>Answer</summary>

`TypeError: '<' not supported between instances of 'dict' and 'dict'`. Tuples compare item by item; with equal priorities the comparison falls through to the dicts, which cannot be ordered. Fix: add a unique, increasing tie-breaker — `(priority, next(counter), task)` with `counter = itertools.count()` — which also makes equal priorities come out first-in, first-out.

`heapq` keeps a binary **min-heap** inside an ordinary list: `h[0]` is always the smallest; the children of index i are at 2i+1 and 2i+2. `heappush`/`heappop` are O(log n), `heapify` is O(n), peeking at `h[0]` is O(1). For a **max-heap**, push negated priorities, or since Python 3.14 use `heapq.heappush_max`, `heappop_max` and `heapify_max`. For the k largest of n items, `heapq.nlargest(k, items)` runs in O(n log k).

Lesson: [Data structures · Heaps with heapq](04-data-structures/05_heapq_and_priority_queues.ipynb)

</details>

**Q54. What does this print? When is `bisect` not enough?**

```python
import bisect
xs = [1, 2, 2, 2, 5]
print(bisect.bisect_left(xs, 2), bisect.bisect_right(xs, 2))
```

<details><summary>Answer</summary>

`1 4`. On a sorted list, `bisect_left(xs, x)` returns the first index whose item is `>= x` (insert *before* equal items); `bisect_right` returns the first index whose item is `> x` (insert *after* them). Their difference counts the copies of `x` (3 here), and `bisect_right(xs, hi) - bisect_left(xs, lo)` counts the items in `[lo, hi]` — both in O(log n). `key=` is supported since Python 3.10.

`insort` finds the position in O(log n) but inserting into the list shifts items, so it is **O(n)**. With many inserts and deletes mixed with ordered queries, use `sortedcontainers.SortedList` (a third-party package, also available on LeetCode) — roughly O(log n) per update; see the [sortedcontainers lesson](04-data-structures/07_sortedcontainers.ipynb).

Lesson: [Data structures · Bisect and sorted lists](04-data-structures/06_bisect_and_sorted_lists.ipynb)

</details>

**Q55. Pick a structure for each need.**

<details><summary>Answer</summary>

| Need | Structure |
|---|---|
| "Have I seen this ID?" over millions of IDs | `set` — O(1) average membership |
| Find a record by its key | `dict` |
| Undo stack, depth-first search | `list` with `append`/`pop` |
| First-in first-out queue, breadth-first search | `collections.deque` |
| Always take the smallest (or largest) next: scheduling, Dijkstra | `heapq` |
| Count things, top-k most frequent | `collections.Counter` |
| Keep order while inserting and deleting, with range or rank queries | `sortedcontainers.SortedList` (or `bisect` on a list if inserts are rare) |
| Millions of numbers, compact | `array` module or NumPy |

Start from the **operations** you need and how often you do each, then pick the structure that makes the most frequent operation cheap.

Lesson: [Data structures · Choosing the right structure](04-data-structures/10_choosing_the_right_structure.ipynb)

</details>

**Q56. Is building a string with `+=` in a loop O(n²)? What should you do instead?**

<details><summary>Answer</summary>

In principle yes: strings are immutable, so each `+=` may copy everything built so far — 1 + 2 + … + n character copies, O(n²). CPython has an optimisation that often extends the string in place when nothing else refers to it, so it can look fast in a quick test; but that is an implementation detail, other Pythons lack it, and it breaks as soon as another reference exists. The reliable idiom is to collect the pieces in a list and join once:

```python
parts = []
for row in rows:
    parts.append(format_row(row))
report = "\n".join(parts)        # O(total length)
```

Lesson: [Data structures · Big-O for Python built-ins](04-data-structures/01_big_o_for_python_builtins.ipynb)

</details>

---

## Practical / coding

**Q57. Two Sum: return the indexes of the two numbers that add up to `target`.** ([LeetCode 1 · Easy](https://leetcode.com/problems/two-sum/))

<details><summary>Answer</summary>

```python
def two_sum(nums, target):
    seen = {}                          # value -> index
    for i, x in enumerate(nums):
        if target - x in seen:
            return [seen[target - x], i]
        seen[x] = i
    return []

print(two_sum([2, 7, 11, 15], 9), two_sum([3, 3], 6))   # [0, 1] [0, 1]
```

One pass, O(n) time and O(n) extra space, versus O(n²) for checking every pair. Checking *before* inserting means an element is never paired with itself, and duplicates (`[3, 3]`) still work. Say the trade-off aloud: we spend memory (the dict) to buy time.

Lesson: [Basics · Dictionaries](01-basics/09_dictionaries.ipynb)

</details>

**Q58. Group words that are anagrams of each other.** ([LeetCode 49 · Medium](https://leetcode.com/problems/group-anagrams/))

<details><summary>Answer</summary>

```python
from collections import defaultdict

def group_anagrams(words):
    groups = defaultdict(list)
    for w in words:
        groups["".join(sorted(w))].append(w)     # same letters -> same key
    return list(groups.values())

print(group_anagrams(["eat", "tea", "tan", "ate", "nat", "bat"]))
# [['eat', 'tea', 'ate'], ['tan', 'nat'], ['bat']]
```

The key idea is a **canonical form**: anagrams share the same sorted letters. Cost O(n · k log k) for n words of length k. For lowercase letters only, a 26-count tuple as the key gives O(n · k). `defaultdict(list)` removes the "is the key there yet?" check.

Lesson: [Data structures · The collections module](04-data-structures/04_collections_module.ipynb)

</details>

**Q59. Return the k most frequent elements of a list.** ([LeetCode 347 · Medium](https://leetcode.com/problems/top-k-frequent-elements/))

<details><summary>Answer</summary>

```python
from collections import Counter
import heapq

def top_k_frequent(nums, k):
    counts = Counter(nums)                                   # O(n)
    return heapq.nlargest(k, counts, key=counts.get)         # O(m log k), m distinct

print(top_k_frequent([1, 1, 1, 2, 2, 3], 2))                 # [1, 2]
```

Count in O(n), then keep only the k best with a heap: O(n + m log k) instead of sorting all m distinct values in O(m log m). `Counter(nums).most_common(k)` does the same and is the idiomatic one-liner. If asked for strictly linear time: **bucket sort** by frequency (a list of buckets indexed by count, read from the highest).

Lesson: [Data structures · Heaps with heapq](04-data-structures/05_heapq_and_priority_queues.ipynb)

</details>

**Q60. Implement an LRU cache with O(1) `get` and `put`.** ([LeetCode 146 · Medium](https://leetcode.com/problems/lru-cache/))

<details><summary>Answer</summary>

```python
from collections import OrderedDict

class LRUCache:
    def __init__(self, capacity):
        self.capacity = capacity
        self.data = OrderedDict()

    def get(self, key):
        if key not in self.data:
            return -1
        self.data.move_to_end(key)            # now the most recently used
        return self.data[key]

    def put(self, key, value):
        if key in self.data:
            self.data.move_to_end(key)
        self.data[key] = value
        if len(self.data) > self.capacity:
            self.data.popitem(last=False)     # evict the least recently used
```

`OrderedDict` keeps keys in usage order with O(1) `move_to_end` and `popitem(last=False)`. Interviewers may then ask for the version underneath: a dict from key to node plus a **doubly linked list** of nodes, so a node can be unlinked and moved to the front in O(1). For memoising a function, `functools.lru_cache` already does all this.

Lesson: [Data structures · The collections module](04-data-structures/04_collections_module.ipynb)

</details>

**Q61. Count the HTTP status codes in a 50 GB log file on a machine with 8 GB of RAM.**

<details><summary>Answer</summary>

```python
from collections import Counter

def read_lines(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        yield from f                          # one line at a time

def status_codes(lines):
    for line in lines:
        fields = line.split()
        if len(fields) > 8:
            yield fields[8]                   # position depends on the log format

counts = Counter(status_codes(read_lines("access.log")))
print(counts.most_common(5))
```

Never call `f.read()` or `readlines()` on a huge file. A file object yields one line at a time, so a **generator pipeline** keeps memory at O(one line + number of distinct codes) whatever the file size; each stage stays small and testable. If it is too slow, profile first; then split the file into byte ranges and count chunks in separate processes, merging the `Counter`s with `+`.

Lesson: [Advanced · Generators](03-advanced/01_generators.ipynb)

</details>

**Q62. Design a small inventory system: what classes, how do you enforce rules, how do you test it?**

<details><summary>Answer</summary>

- **Data**: a `@dataclass(frozen=True)` `Product` (sku, name, price in integer cents or `Decimal` — never float for money).
- **Behaviour and rules**: an `Inventory` class that owns a dict from sku to quantity and changes it only through methods (`add_stock`, `remove_stock`) that check the rules — no negative quantities, no unknown skus. The **invariant** lives in one place.
- **Errors**: a small hierarchy — `InventoryError(Exception)` with subclasses `UnknownProduct` and `OutOfStock` carrying useful details — so callers can catch one family or a specific case.
- **Boundaries**: keep file I/O (JSON) and the command-line interface outside the core class, so the core is easy to test.
- **Tests**: pytest for the normal path, boundaries (removing exactly the stock on hand), and every error with `pytest.raises(OutOfStock)`.

Lesson: [Projects · Project 03 — Inventory system](05-projects/03_inventory_or_bank_system.ipynb)

</details>

---

## Where to practise

- [Python FAQ — Programming](https://docs.python.org/3/faq/programming.html) — official answers to classic questions: shared defaults, closures in loops, copying, `is` vs `==`.
- [Python FAQ — Design and History](https://docs.python.org/3/faq/design.html) — "why does Python do it this way?" questions (floats, explicit `self`, why lists are not hashable).
- [The Python Tutorial](https://docs.python.org/3/tutorial/) — the official tour; re-read a chapter when an answer above felt shaky.
- [LeetCode 146 — LRU Cache (Medium)](https://leetcode.com/problems/lru-cache/) — combines dicts, ordering and O(1) design in one exercise.
- [LeetCode 49 — Group Anagrams (Medium)](https://leetcode.com/problems/group-anagrams/) — practise hashing to a canonical key with `defaultdict`.
