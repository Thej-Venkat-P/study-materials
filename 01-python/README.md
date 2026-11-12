# 01 · Python — from zero to advanced

> **Status: complete (2026-11-12).** All 50 lessons, the 3 projects and the interview bank are written, executed and checked; every lesson follows the [lesson format](../README.md#how-lessons-work) and links to the next one.

Python assuming no prior Python: syntax, types and control flow → collections and functions → OOP and the data model → generators, decorators and context managers → performance and concurrency → Python's own data structures (collections, heapq, bisect, sortedcontainers) with complexity and visuals. Ends with small projects.

**Prerequisites:** none — start here.
**Format:** Jupyter notebooks (read the saved outputs, then run and modify).

## Curriculum

### 01-basics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Getting started](01-basics/01_getting_started.ipynb) | Core | notebook | what Python is; REPL vs script vs notebook; `print`; comments; reading tracebacks | ready |
| 02 | [Variables and types](01-basics/02_variables_and_types.ipynb) | Core | notebook | names and assignment; `int`/`float`/`bool`/`str`/`None`; `type()`; dynamic typing; naming rules | ready |
| 03 | [Numbers and operators](01-basics/03_numbers_and_operators.ipynb) | Core | notebook | arithmetic, `//`, `%`, `**`, precedence; unbounded ints; float precision (0.1+0.2); `round`; `math`; decimal/fractions teaser | ready |
| 04 | [Strings](01-basics/04_strings.ipynb) | Core | notebook | indexing/slicing (incl. negative indexes); methods; f-strings and format spec; escapes; immutability; Unicode basics | ready |
| 05 | [Conditionals](01-basics/05_conditionals.ipynb) | Core | notebook | comparisons; `and`/`or`/`not` and short-circuiting; truthiness; `if`/`elif`/`else`; ternary; `match` basics | ready |
| 06 | [Loops](01-basics/06_loops.ipynb) | Core | notebook | while, for, range; break/continue; for…else; enumerate and zip; nested loops; accumulate/count/search patterns | ready |
| 07 | [Lists](01-basics/07_lists.ipynb) | Core | notebook | create/index/slice/mutate; methods; nested lists; `sort` vs `sorted` with `key`; membership; first comprehensions | ready |
| 08 | [Tuples and unpacking](01-basics/08_tuples_and_unpacking.ipynb) | Core | notebook | immutability; packing/unpacking; star-unpacking; swapping; multiple return values; tuple vs list | ready |
| 09 | [Dictionaries](01-basics/09_dictionaries.ipynb) | Core | notebook | key→value model; CRUD; `get`/`setdefault`; iterating `items()`; nested (JSON-like) dicts; counting/grouping patterns | ready |
| 10 | [Sets](01-basics/10_sets.ipynb) | Core | notebook | uniqueness; set algebra; frozenset; membership speed | ready |
| 11 | [Functions](01-basics/11_functions.ipynb) | Core | notebook | def/return; parameters vs arguments; defaults; `*args`/`**kwargs`; keyword-only and positional-only; docstrings; LEGB intro | ready |
| 12 | [Files and I/O](01-basics/12_files_and_io.ipynb) | Core | notebook | `input`; `open`/`with`; modes; csv and json modules; pathlib basics; encodings | ready |
| 13 | [Errors and exceptions](01-basics/13_errors_and_exceptions.ipynb) | Core | notebook | try/except/else/finally; raise; common exceptions; custom exceptions; EAFP | ready |
| 14 | [Modules packages and envs](01-basics/14_modules_packages_and_envs.ipynb) | Core | notebook | import forms; `if __name__ == "__main__"`; stdlib tour; pip + venv; requirements; project layout | ready |

### 02-intermediate

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [References mutability copying](02-intermediate/01_references_mutability_copying.ipynb) | Core | notebook | names vs objects; `id`/`is`/`==`; aliasing; shallow vs deep copy; mutable default trap; small-int caching | ready |
| 02 | [Comprehensions and functional tools](02-intermediate/02_comprehensions_and_functional_tools.ipynb) | Core | notebook | list/dict/set comprehensions; generator expressions; lambda; map/filter; sorted/min/max with `key`; any/all | ready |
| 03 | [Scope and closures](02-intermediate/03_scope_and_closures.ipynb) | Core | notebook | LEGB in depth; global/nonlocal; closures and cells; late-binding pitfall; function factories | ready |
| 04 | [OOP classes and objects](02-intermediate/04_oop_classes_and_objects.ipynb) | Core | notebook | class vs instance attributes; `__init__`/`self`; methods; `@classmethod`/`@staticmethod`; `_x`/`__x` conventions | ready |
| 05 | [OOP inheritance and composition](02-intermediate/05_oop_inheritance_and_composition.ipynb) | Core | notebook | `super()`; overriding; MRO and the diamond problem; mixins; composition over inheritance; ABCs; duck typing and Protocols | ready |
| 06 | [Python data model](02-intermediate/06_python_data_model.ipynb) | Core | notebook | dunders (`__repr__`, `__eq__`/`__hash__`, ordering, `__len__`, `__getitem__`, `__iter__`, `__contains__`, `__call__`); operator overloading; `@property` | ready |
| 07 | [Dataclasses enums namedtuples](02-intermediate/07_dataclasses_enums_namedtuples.ipynb) | Core | notebook | `@dataclass` (frozen, order, slots, default_factory); Enum/StrEnum; NamedTuple; comparison table of when to use which | ready |
| 08 | [Iterators and iteration protocol](02-intermediate/08_iterators_and_iteration_protocol.ipynb) | Core | notebook | iterable vs iterator; `iter`/`next`; StopIteration; custom iterators; how `for` really works | ready |
| 09 | [Strings text and regex](02-intermediate/09_strings_text_and_regex.ipynb) | Core | notebook | `join` performance; format mini-language; `re` (search/match/findall/sub, groups, flags); when not to use regex | ready |
| 10 | [Dates times and stdlib tour](02-intermediate/10_dates_times_and_stdlib_tour.ipynb) | Core | notebook | datetime/timedelta/zoneinfo; parsing and formatting; tour of os, sys, shutil, random, statistics, argparse, logging | ready |
| 11 | [Testing and debugging](02-intermediate/11_testing_and_debugging.ipynb) | Core | notebook | assert; pytest (fixtures, parametrize); doctest; `breakpoint()`/pdb and the VS Code debugger; logging levels | ready |
| 12 | [Type hints](02-intermediate/12_type_hints.ipynb) | Core | notebook | built-in generics; `X | None`; TypedDict; Protocol; Callable; PEP 695 generics; mypy/pyright idea; static vs runtime | ready |

### 03-advanced

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Generators](03-advanced/01_generators.ipynb) | Core | notebook | `yield`; laziness; generator functions vs expressions; pipelines; `yield from`; send/throw/close; infinite generators | ready |
| 02 | [Decorators](03-advanced/02_decorators.ipynb) | Core | notebook | functions as objects → closures → decorators; `@` desugaring; `functools.wraps`; decorators with arguments; stacking order; class decorators; real uses (timer, retry, cache, register) | ready |
| 03 | [Context managers](03-advanced/03_context_managers.ipynb) | Core | notebook | the `with` protocol; `__enter__`/`__exit__`; exceptions inside `__exit__`; `@contextmanager`; `suppress`; ExitStack; real uses (files, locks, timers, transactions) | ready |
| 04 | [Functools and itertools](03-advanced/04_functools_and_itertools.ipynb) | Core | notebook | `cache`/`lru_cache` (fib timing plot); partial; reduce; singledispatch; cached_property; chain, islice, groupby (gotcha), product/permutations/combinations, accumulate, pairwise, batched, tee | ready |
| 05 | [Descriptors and attribute access](03-advanced/05_descriptors_and_attribute_access.ipynb) | Stretch | notebook | `__getattr__`/`__getattribute__`/`__setattr__`; how `@property` works; `__get__`/`__set__`/`__set_name__`; a validator example | ready |
| 06 | [Metaclasses and class creation](03-advanced/06_metaclasses_and_class_creation.ipynb) | Stretch | notebook | classes are objects; `type()`; `__new__` vs `__init__`; `__init_subclass__`; when (rarely) to use a metaclass | ready |
| 07 | [Memory and performance](03-advanced/07_memory_and_performance.ipynb) | Core | notebook | refcounting and the cyclic GC; `sys.getsizeof`; `__slots__` (memory plot); interning; timeit; cProfile; algorithmic wins vs micro-optimisations | ready |
| 08 | [Concurrency threads processes GIL](03-advanced/08_concurrency_threads_processes_gil.ipynb) | Core | notebook | concurrency vs parallelism; CPU-bound vs I/O-bound; threading; the GIL; multiprocessing; `concurrent.futures`; free-threaded Python 3.13/3.14 (PEP 703/779, dated note); races and locks | ready |
| 09 | [Asyncio](03-advanced/09_asyncio.ipynb) | Core | notebook | event-loop mental model; coroutines; async/await; tasks; gather; timeouts; async iterators/context managers; blocking-call pitfalls | ready |
| 10 | [Packaging and tooling](03-advanced/10_packaging_and_tooling.ipynb) | Core | notebook | pyproject.toml; src layout; editable installs; uv/pip/pipx/poetry landscape (dated); ruff, black, mypy; pre-commit | ready |
| 11 | [Pythonic idioms and gotchas](03-advanced/11_pythonic_idioms_and_gotchas.ipynb) | Core | notebook | EAFP vs LBYL; walrus; unpacking tricks; chained comparisons; classic "what does this print?" traps; shadowing built-ins; float equality | ready |

### 04-data-structures

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Big O for Python built-ins](04-data-structures/01_big_o_for_python_builtins.ipynb) | Core | notebook | cost of list/dict/set/deque/str operations; measuring with timeit | ready |
| 02 | [List internals](04-data-structures/02_list_internals.ipynb) | Core | notebook | dynamic arrays; over-allocation; amortised O(1) append; costs of insert and `pop(0)` | ready |
| 03 | [Dict and set internals](04-data-structures/03_dict_and_set_internals.ipynb) | Core | notebook | hashing; open addressing and probing; load factor and resizing; compact ordered dicts; hashability rules; worst cases | ready |
| 04 | [Collections module](04-data-structures/04_collections_module.ipynb) | Core | notebook | deque (O(1) ends, maxlen windows), Counter, defaultdict, OrderedDict (`move_to_end` → LRU), ChainMap, namedtuple | ready |
| 05 | [Heapq and priority queues](04-data-structures/05_heapq_and_priority_queues.ipynb) | Core | notebook | a heap stored as an array; push/pop/heapify costs; nlargest/nsmallest; max-heap trick; tie-breaking with tuples; `heapq.merge`; top-k; scheduling; LeetCode links | ready |
| 06 | [Bisect and sorted lists](04-data-structures/06_bisect_and_sorted_lists.ipynb) | Core | notebook | bisect_left/right; insort; `key=` (3.10+); keeping order; insort is O(n) | ready |
| 07 | [Sortedcontainers](04-data-structures/07_sortedcontainers.ipynb) | Core | notebook | SortedList/SortedDict/SortedSet API, internals (list of lists), complexity; vs heapq vs bisect; interview uses (sliding-window median, Contains Duplicate III, My Calendar); available on LeetCode | ready |
| 08 | [Stacks queues and thread safe queues](04-data-structures/08_stacks_queues_and_thread_safe_queues.ipynb) | Core | notebook | list as stack; deque as queue; `queue.Queue`/LifoQueue/PriorityQueue; producer–consumer | ready |
| 09 | [Arrays bytes and memoryview](04-data-structures/09_arrays_bytes_and_memoryview.ipynb) | Stretch | notebook | array module; bytes/bytearray; memoryview (zero-copy); struct; when to switch to NumPy | ready |
| 10 | [Choosing the right structure](04-data-structures/10_choosing_the_right_structure.ipynb) | Core | notebook | decision flowchart; operation→structure cheat sheet; case studies; links to DSA patterns | ready |

### 05-projects

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [CLI todo app](05-projects/01_cli_todo_app.ipynb) | Core | notebook | argparse, JSON persistence, pytest tests | ready |
| 02 | [Text analyzer](05-projects/02_text_analyzer.ipynb) | Core | notebook | files, Counter, regex, summary plot | ready |
| 03 | [Inventory or bank system](05-projects/03_inventory_or_bank_system.ipynb) | Core | notebook | OOP, dataclasses, exceptions, tests | ready |

## Track files

- [`interview.md`](interview.md) — 62 interview questions (basics → internals) with collapsible answers, each linked to the lesson that teaches it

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
