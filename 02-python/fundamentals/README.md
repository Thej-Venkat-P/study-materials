<!-- kb_id: py-fund-readme | version: 5.0 | updated: 2026-07-19 -->

# Python Fundamentals — Curriculum

**Audience:** absolute beginner → solid intermediate (interview-ready on core language)  
**Main learning medium:** one Jupyter notebook per module (`lessons/<module>/lesson.ipynb`) — markdown = theory, code cells = live practice  
**Version:** 5.0 (module-based redesign)

## How this curriculum was designed

Ordering follows mainstream beginner Python syllabi, including:

- [CS50’s Introduction to Programming with Python (CS50P) syllabus](https://cs50.harvard.edu/python/syllabus/) — functions/variables → conditionals → loops → exceptions → files → classes  
- University intro courses (e.g. control structures before data structures / OOP)  
- Practical beginner tracks (*Automate the Boring Stuff* style: print → variables → flow control early)

**Deliberate choice:** We do **not** start with “names vs objects / memory.” That comes in **Module 09**, *after* you already use lists and dicts — so aliasing and `deepcopy` have concrete motivation.

## How to study

```bash
source .venv/bin/activate
jupyter lab 02-python/fundamentals/lessons/01_getting_started/lesson.ipynb
```

For each module:

1. Open `lesson.ipynb`  
2. Read every markdown cell  
3. Run every code cell; change values and re-run  
4. Do the **Try this** prompts  
5. Optionally: `python smoke.py` in that folder (CI / quick check)

Interview drill (after modules, or alongside later ones): [`interview/questions.md`](interview/questions.md)

---

## Curriculum map (do in order)

| # | Module folder | What you learn | Est. time |
|---|----------------|----------------|-----------|
| 01 | [`lessons/01_getting_started/`](lessons/01_getting_started/) | What Python is; `print`; comments; running code; reading errors | 30–45m |
| 02 | [`lessons/02_variables_types_operators/`](lessons/02_variables_types_operators/) | Variables; `int`/`float`/`bool`/`str`; arithmetic; `type()`; conversions; comparisons | 45–60m |
| 03 | [`lessons/03_strings/`](lessons/03_strings/) | Indexing/slicing; methods; f-strings; string immutability | 45–60m |
| 04 | [`lessons/04_conditionals/`](lessons/04_conditionals/) | **`if` / `elif` / `else`**; `and`/`or`/`not`; truthy/falsy; nested `if` | 60–75m |
| 05 | [`lessons/05_loops/`](lessons/05_loops/) | **`while` / `for`**; `range`; `break`/`continue`; `enumerate`/`zip` | 60–90m |
| 06 | [`lessons/06_lists_and_tuples/`](lessons/06_lists_and_tuples/) | Lists (mutate, methods); nested lists; tuples; unpacking | 60–75m |
| 07 | [`lessons/07_dictionaries_and_sets/`](lessons/07_dictionaries_and_sets/) | Dict lookups; `.items()`; sets & set operations | 45–60m |
| 08 | [`lessons/08_functions/`](lessons/08_functions/) | `def`/`return`; defaults; `*args`/`**kwargs`; scope intro; comprehensions; **mutable default trap** | 75–90m |
| 09 | [`lessons/09_mutability_references_copying/`](lessons/09_mutability_references_copying/) | Names as references (“pointers”); `is`/`==`; aliasing; **shallow vs `deepcopy`**; hashing | 75–90m |
| 10 | [`lessons/10_exceptions_and_files/`](lessons/10_exceptions_and_files/) | `try`/`except`/`else`/`finally`; `raise`; `pathlib` + `with` | 60–75m |
| 11 | [`lessons/11_modules_packages_venv/`](lessons/11_modules_packages_venv/) | `import`; `__main__` guard; venv + pip | 45–60m |
| 12 | [`lessons/12_classes_oop/`](lessons/12_classes_oop/) | Classes; `self`; properties; inheritance intro; `BankAccount` | 75–90m |

**Total:** roughly **12–18 hours** of focused study (longer if you expand Try-this exercises).

---

## What’s in each module folder

```text
lessons/0N_topic/
  README.md      # topics list + how to study
  lesson.ipynb   # PRIMARY teaching material
  smoke.py       # short runnable check (also used by repo test harness)
```

---

## Outcomes after finishing

You should be able to:

1. Write programs using **`if` / `elif` / `else`**, **`for`**, and **`while`** confidently  
2. Use strings, lists, tuples, dicts, and sets appropriately  
3. Write functions with clear inputs/outputs and avoid mutable-default bugs  
4. Explain why `b = a` shares a list, and when you need `copy` vs `deepcopy`  
5. Handle errors and simple files; structure a module with a `__main__` guard  
6. Build a small class with validation (`BankAccount`)

---

## Next tracks

- [Advanced Python](../advanced/) — decorators, generators, GIL, async  
- [Stdlib & tooling](../stdlib-and-tooling/) — pathlib deep dive, collections, packaging  
- [Python for Data Science](../for-data-science/) — NumPy / pandas with online datasets  
