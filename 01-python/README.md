# 01 · Python — from zero to advanced

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

Python assuming no prior Python: syntax, types and control flow → collections and functions → OOP and the data model → generators, decorators and context managers → performance and concurrency → Python's own data structures (collections, heapq, bisect, sortedcontainers) with complexity and visuals. Ends with small projects.

**Prerequisites:** none — start here.
**Format:** Jupyter notebooks (read the saved outputs, then run and modify).

## Curriculum

### 01-basics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Getting started | Core | notebook | what Python is; REPL vs script vs notebook; `print`; comments; reading tracebacks | planned |
| 02 | Variables and types | Core | notebook | names and assignment; `int`/`float`/`bool`/`str`/`None`; `type()`; dynamic typing; naming rules | planned |
| 03 | Numbers and operators | Core | notebook | arithmetic, `//`, `%`, `**`, precedence; unbounded ints; float precision (0.1+0.2); `round`; `math`; decimal/fractions teaser | planned |
| 04 | Strings | Core | notebook | indexing/slicing (incl. negative indexes); methods; f-strings and format spec; escapes; immutability; Unicode basics | planned |
| 05 | Conditionals | Core | notebook | comparisons; `and`/`or`/`not` and short-circuiting; truthiness; `if`/`elif`/`else`; ternary; `match` basics | planned |
| 06 | [Loops](01-basics/06_loops.ipynb) | Core | notebook | while, for, range; break/continue; for…else; enumerate and zip; nested loops; accumulate/count/search patterns | ready |
| 07 | Lists | Core | notebook | create/index/slice/mutate; methods; nested lists; `sort` vs `sorted` with `key`; membership; first comprehensions | planned |
| 08 | Tuples and unpacking | Core | notebook | immutability; packing/unpacking; star-unpacking; swapping; multiple return values; tuple vs list | planned |
| 09 | Dictionaries | Core | notebook | key→value model; CRUD; `get`/`setdefault`; iterating `items()`; nested (JSON-like) dicts; counting/grouping patterns | planned |
| 10 | Sets | Core | notebook | uniqueness; set algebra; frozenset; membership speed | planned |
| 11 | Functions | Core | notebook | def/return; parameters vs arguments; defaults; `*args`/`**kwargs`; keyword-only and positional-only; docstrings; LEGB intro | planned |
| 12 | Files and I/O | Core | notebook | `input`; `open`/`with`; modes; csv and json modules; pathlib basics; encodings | planned |
| 13 | Errors and exceptions | Core | notebook | try/except/else/finally; raise; common exceptions; custom exceptions; EAFP | planned |
| 14 | Modules packages and envs | Core | notebook | import forms; `if __name__ == "__main__"`; stdlib tour; pip + venv; requirements; project layout | planned |

### 02-intermediate

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | References mutability copying | Core | notebook | names vs objects; `id`/`is`/`==`; aliasing; shallow vs deep copy; mutable default trap; small-int caching | planned |
| 02 | Comprehensions and functional tools | Core | notebook | list/dict/set comprehensions; generator expressions; lambda; map/filter; sorted/min/max with `key`; any/all | planned |
| 03 | Scope and closures | Core | notebook | LEGB in depth; global/nonlocal; closures and cells; late-binding pitfall; function factories | planned |
| 04 | OOP classes and objects | Core | notebook | class vs instance attributes; `__init__`/`self`; methods; `@classmethod`/`@staticmethod`; `_x`/`__x` conventions | planned |
| 05 | OOP inheritance and composition | Core | notebook | `super()`; overriding; MRO and the diamond problem; mixins; composition over inheritance; ABCs; duck typing and Protocols | planned |
| 06 | Python data model | Core | notebook | dunders (`__repr__`, `__eq__`/`__hash__`, ordering, `__len__`, `__getitem__`, `__iter__`, `__contains__`, `__call__`); operator overloading; `@property` | planned |
| 07 | Dataclasses enums namedtuples | Core | notebook | `@dataclass` (frozen, order, slots, default_factory); Enum/StrEnum; NamedTuple; comparison table of when to use which | planned |
| 08 | Iterators and iteration protocol | Core | notebook | iterable vs iterator; `iter`/`next`; StopIteration; custom iterators; how `for` really works | planned |
| 09 | Strings text and regex | Core | notebook | `join` performance; format mini-language; `re` (search/match/findall/sub, groups, flags); when not to use regex | planned |
| 10 | Dates times and stdlib tour | Core | notebook | datetime/timedelta/zoneinfo; parsing and formatting; tour of os, sys, shutil, random, statistics, argparse, logging | planned |
| 11 | Testing and debugging | Core | notebook | assert; pytest (fixtures, parametrize); doctest; `breakpoint()`/pdb and the VS Code debugger; logging levels | planned |
| 12 | Type hints | Core | notebook | built-in generics; `X | None`; TypedDict; Protocol; Callable; PEP 695 generics; mypy/pyright idea; static vs runtime | planned |

### 03-advanced

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Generators | Core | notebook | `yield`; laziness; generator functions vs expressions; pipelines; `yield from`; send/throw/close; infinite generators | planned |
| 02 | Decorators | Core | notebook | functions as objects → closures → decorators; `@` desugaring; `functools.wraps`; decorators with arguments; stacking order; class decorators; real uses (timer, retry, cache, register) | planned |
| 03 | Context managers | Core | notebook | the `with` protocol; `__enter__`/`__exit__`; exceptions inside `__exit__`; `@contextmanager`; `suppress`; ExitStack; real uses (files, locks, timers, transactions) | planned |
| 04 | Functools and itertools | Core | notebook | `cache`/`lru_cache` (fib timing plot); partial; reduce; singledispatch; cached_property; chain, islice, groupby (gotcha), product/permutations/combinations, accumulate, pairwise, batched, tee | planned |
| 05 | Descriptors and attribute access | Stretch | notebook | `__getattr__`/`__getattribute__`/`__setattr__`; how `@property` works; `__get__`/`__set__`/`__set_name__`; a validator example | planned |
| 06 | Metaclasses and class creation | Stretch | notebook | classes are objects; `type()`; `__new__` vs `__init__`; `__init_subclass__`; when (rarely) to use a metaclass | planned |
| 07 | Memory and performance | Core | notebook | refcounting and the cyclic GC; `sys.getsizeof`; `__slots__` (memory plot); interning; timeit; cProfile; algorithmic wins vs micro-optimisations | planned |
| 08 | Concurrency threads processes GIL | Core | notebook | concurrency vs parallelism; CPU-bound vs I/O-bound; threading; the GIL; multiprocessing; `concurrent.futures`; free-threaded Python 3.13/3.14 (PEP 703/779, dated note); races and locks | planned |
| 09 | Asyncio | Core | notebook | event-loop mental model; coroutines; async/await; tasks; gather; timeouts; async iterators/context managers; blocking-call pitfalls | planned |
| 10 | Packaging and tooling | Core | notebook | pyproject.toml; src layout; editable installs; uv/pip/pipx/poetry landscape (dated); ruff, black, mypy; pre-commit | planned |
| 11 | Pythonic idioms and gotchas | Core | notebook | EAFP vs LBYL; walrus; unpacking tricks; chained comparisons; classic "what does this print?" traps; shadowing built-ins; float equality | planned |

### 04-data-structures

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Big O for Python built-ins | Core | notebook | cost of list/dict/set/deque/str operations; measuring with timeit | planned |
| 02 | List internals | Core | notebook | dynamic arrays; over-allocation; amortised O(1) append; costs of insert and `pop(0)` | planned |
| 03 | Dict and set internals | Core | notebook | hashing; open addressing and probing; load factor and resizing; compact ordered dicts; hashability rules; worst cases | planned |
| 04 | Collections module | Core | notebook | deque (O(1) ends, maxlen windows), Counter, defaultdict, OrderedDict (`move_to_end` → LRU), ChainMap, namedtuple | planned |
| 05 | Heapq and priority queues | Core | notebook | a heap stored as an array; push/pop/heapify costs; nlargest/nsmallest; max-heap trick; tie-breaking with tuples; `heapq.merge`; top-k; scheduling; LeetCode links | planned |
| 06 | Bisect and sorted lists | Core | notebook | bisect_left/right; insort; `key=` (3.10+); keeping order; insort is O(n) | planned |
| 07 | Sortedcontainers | Core | notebook | SortedList/SortedDict/SortedSet API, internals (list of lists), complexity; vs heapq vs bisect; interview uses (sliding-window median, Contains Duplicate III, My Calendar); available on LeetCode | planned |
| 08 | Stacks queues and thread safe queues | Core | notebook | list as stack; deque as queue; `queue.Queue`/LifoQueue/PriorityQueue; producer–consumer | planned |
| 09 | Arrays bytes and memoryview | Stretch | notebook | array module; bytes/bytearray; memoryview (zero-copy); struct; when to switch to NumPy | planned |
| 10 | Choosing the right structure | Core | notebook | decision flowchart; operation→structure cheat sheet; case studies; links to DSA patterns | planned |

### 05-projects

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | CLI todo app | Core | notebook | argparse, JSON persistence, pytest tests | planned |
| 02 | Text analyzer | Core | notebook | files, Counter, regex, summary plot | planned |
| 03 | Inventory or bank system | Core | notebook | OOP, dataclasses, exceptions, tests | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

## Sources and further study

Links are checked online before the track is marked complete.

- [CS50P (Harvard)](https://cs50.harvard.edu/python/)
- [Python tutorial](https://docs.python.org/3/tutorial/)
- [Python data model](https://docs.python.org/3/reference/datamodel.html)
- [functools / itertools / heapq / bisect / collections](https://docs.python.org/3/library/)
- [sortedcontainers docs](https://grantjenks.com/docs/sortedcontainers/)
- [TimeComplexity wiki](https://wiki.python.org/moin/TimeComplexity)
- [Real Python learning paths](https://realpython.com/learning-paths/)
- [Python Tutor (visualiser)](https://pythontutor.com/)
- [PEP 703 / PEP 779 (free-threading)](https://peps.python.org/pep-0779/)
- [asyncio docs](https://docs.python.org/3/library/asyncio.html)
