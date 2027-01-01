# Clean code and design principles — naming, SOLID, design patterns in Python, code smells and refactoring

**02 · Core CS › Software engineering · Lesson 10** · ~90 min · Level: Core · Prerequisites: [lesson 08 — Testing and quality](08_testing_and_quality.md), [Python OOP — classes and objects](../../01-python/02-intermediate/04_oop_classes_and_objects.ipynb) · updated: 2026-11-20

## What you'll learn

- Explain why **readability** is the main quality of code, and apply naming and function-design rules.
- State the five **SOLID** principles with a small Python example for each, and explain **DRY**, **KISS** and **YAGNI** (and when each is misused).
- Implement four classic **design patterns** in Python: **strategy**, **factory**, **observer** and **adapter**, and say when a plain function is enough.
- Recognise common **code smells** and name the refactoring that fixes each.
- **Refactor** safely: small steps, tests first, behaviour unchanged.
- Apply the same practices to **data science code**: notebooks to modules, pure functions, configuration out of code.

## Big picture

Code is **read far more often than it is written**: by reviewers, by teammates, and by you in six months. Clean code is code that a competent colleague can **understand and change safely**. It is not about cleverness or beauty; it is about reducing the cost of the next change. A well-known remark attributed to Martin Fowler captures it: any fool can write code a computer can understand, but good programmers write code humans can understand.

An analogy: **a well-organised kitchen**. Knives are where you expect them, each pan has one use, labels are honest, and a new cook can start cooking without asking. A messy kitchen still produces meals, but every meal is slower, riskier and more likely to end in a fire.

| Messy code | Clean code |
|---|---|
| Names like `d`, `tmp2`, `process()` | Names that say what and why |
| 200-line functions doing five things | Small functions with one job |
| Copy-pasted blocks | One place per piece of knowledge |
| Everything depends on everything | Small, clear interfaces between parts |
| Changing one thing breaks three others | Changes stay local, tests catch mistakes |

Principles are **heuristics, not laws**. They exist to serve one goal (cheaper change) and can be over-applied: a pattern added "for flexibility" that nobody needs is itself a smell. The Python language adds its own twist: functions are objects, duck typing replaces many interfaces, and several textbook patterns shrink to a few lines (see section 4).

The examples below were run in a scratch folder with Python 3.14 while writing this lesson, and the printed outputs are real.

## 1. Naming and functions

**Names** are the main documentation. Rules:

- **Reveal intent.** `days_since_signup` beats `d`. If a name needs a comment, rename it.
- **Be precise and consistent.** Pick one word per concept (`fetch` or `get`, not both). Avoid misleading names (`user_list` that is a dictionary).
- **Make them pronounceable and searchable.** `customer_id`, not `cstid`; named constants instead of magic numbers (`PREMIUM_DISCOUNT = 0.10`, not `0.9` scattered about).
- **Follow the language's conventions.** In Python (PEP 8): `snake_case` for functions and variables, `PascalCase` for classes, `UPPER_CASE` for constants, a leading underscore for "internal". Booleans read as questions (`is_active`, `has_header`).
- **Scale the name with the scope.** `i` is fine in a three-line loop; a module-level variable needs a full name.

**Functions** should be small and do **one thing**, at **one level of abstraction**:

- Aim for a handful of lines that you can hold in your head; if you need to scroll or add section comments inside, split it.
- **Few parameters** (three or fewer is a good guide). Many parameters often mean a missing object (group them in a `dataclass`).
- **No surprising side effects.** A function named `get_total` must not also write to a file. Prefer **pure functions** (same input, same output, no changes elsewhere): easy to test and to reason about.
- **Avoid flag arguments** (`process(data, True)`): the caller cannot tell what `True` means. Split into two functions or use a named option.
- **Return early** to avoid deep nesting; handle the error cases first.
- **Comments explain why, not what.** `# retry: the billing API rate-limits bursts` is useful; `# add one to i` is noise. Keep docstrings for the public contract.

### A before and after

A real-looking function from a data script (smelly on purpose):

```python
def proc(d, t):
    r = []
    for x in d:
        if x[2] == "A":
            if t == 1:
                r.append(x[1] * 0.9)
            else:
                r.append(x[1])
    return r

print(proc([("a", 100, "A"), ("b", 50, "B"), ("c", 200, "A")], 1))
```

```
[90.0, 180.0]
```

Now the same behaviour, cleaned up:

```python
from dataclasses import dataclass

PREMIUM_DISCOUNT = 0.10

@dataclass
class Order:
    name: str
    amount: float
    status: str

def active_amounts(orders, premium_customer):
    """Amounts of active orders, discounted for premium customers."""
    factor = 1 - PREMIUM_DISCOUNT if premium_customer else 1
    return [o.amount * factor for o in orders if o.status == "A"]

orders = [Order("a", 100, "A"), Order("b", 50, "B"), Order("c", 200, "A")]
print(active_amounts(orders, premium_customer=True))
```

```
[90.0, 180.0]
```

**What just happened:** both print the same list, so this is a **refactoring**: behaviour unchanged, structure improved. What got better: names say what things are (`orders`, `premium_customer`); the magic `0.9` and `"A"` indexing `x[2]` became a named constant and a named field; the tuple with positions `x[1]` became a `dataclass`; the numeric flag `t == 1` became a readable boolean; the nested `if`s became one comprehension with one condition; and the docstring states the contract. You could now test it by writing one assertion.

## 2. SOLID, DRY, KISS, YAGNI

**SOLID** is five object-oriented design guidelines popularised by Robert C. Martin. They all push towards the same thing: parts that are easy to **change independently**.

| Letter | Principle | One-line meaning | Typical violation |
|---|---|---|---|
| **S** | **Single responsibility** | A module or class has **one reason to change** | A `Report` class that fetches data, computes statistics, formats HTML and e-mails it |
| **O** | **Open/closed** | Open for extension, closed for modification: add behaviour by adding code, not editing tested code | A growing `if kind == ...` chain edited for every new case |
| **L** | **Liskov substitution** | A subclass must be usable wherever its parent is, without surprising callers | A subclass that throws on a method the parent supports |
| **I** | **Interface segregation** | Many small, specific interfaces beat one big one; do not force code to depend on methods it does not use | A `Worker` interface with `eat()` that a robot class must implement as a no-op |
| **D** | **Dependency inversion** | High-level code depends on **abstractions**, not on concrete details; dependencies are passed in | A function that creates its own database connection internally, so you cannot test it without a database |

### S, O and D in code

**Open/closed** is shown in the strategy pattern of section 4. **Dependency inversion** means the reporter below does not care *where* results are stored; it asks for "something with a `save` method", which is injected:

```python
from abc import ABC, abstractmethod

class Store(ABC):
    @abstractmethod
    def save(self, key, value): ...

class MemoryStore(Store):
    def __init__(self):
        self.data = {}
    def save(self, key, value):
        self.data[key] = value

class Reporter:
    def __init__(self, store: Store):     # the dependency is passed in
        self.store = store
    def report(self, name, score):
        self.store.save(name, round(score, 2))

m = MemoryStore()
Reporter(m).report("auc", 0.912345)
print(m.data)
```

```
{'auc': 0.91}
```

**What just happened:** `Reporter` has one job (format and hand over a score) and depends on the abstraction `Store`. In production you pass a database-backed store; in a test you pass `MemoryStore`, with no mocking library needed ([lesson 08](08_testing_and_quality.md): fakes at the boundary). This is **dependency injection**: giving an object its collaborators instead of letting it build them.

### L: a classic violation, run

```python
class Rectangle:
    def __init__(self, w, h):
        self.w, self.h = w, h
    def set_width(self, w):
        self.w = w
    def area(self):
        return self.w * self.h

class Square(Rectangle):
    def set_width(self, w):
        self.w = self.h = w          # a square keeps its sides equal

def widen(rect):
    rect.set_width(5)
    return rect.area()

print(widen(Rectangle(2, 3)), widen(Square(3, 3)))
```

```
15 25
```

**What just happened:** `widen` was written for rectangles and expects "set the width to 5, the height stays 3", so the area is 15. Passing a `Square` gives 25: the subclass changed the behaviour callers rely on, so it is **not substitutable**, even though mathematically a square is a rectangle. The fix is to change the *design*: do not make `Square` a subclass of a mutable `Rectangle`; use immutable shapes or a common `Shape` interface with `area()`. The test for LSP: code written against the parent must keep working, unchanged, with every child.

### DRY, KISS, YAGNI

- **DRY** (Don't Repeat Yourself): every piece of *knowledge* should live in one place. The aim is not "never type the same line twice" but "when the rule changes, you change it once". Warning: **two pieces of code that look alike but change for different reasons are not duplication**; merging them couples unrelated things. A saying: duplication is cheaper than the wrong abstraction. Many teams wait for the third occurrence (the "rule of three") before extracting.
- **KISS** (Keep It Simple): choose the simplest design that works. A dictionary beats a class hierarchy when a dictionary is enough.
- **YAGNI** (You Aren't Gonna Need It): do not build features or flexibility for hypothetical future needs. You will guess wrong, and pay maintenance on the guess. Make today's code easy to change instead.

These three pull against over-engineering, while SOLID pulls against rigidity. Judgement balances them; tests (lesson 08) make that judgement cheaper because you can change your mind.

## 3. Code smells

A **code smell** is a surface symptom that *may* indicate a deeper design problem (a term popularised by Kent Beck and Martin Fowler). It is a prompt to look, not proof of a bug. Common smells and their usual cure:

| Smell | What you see | Typical refactoring |
|---|---|---|
| **Long function** | Scrolling, section comments inside | **Extract function** |
| **Large class / god object** | One class that knows everything | Split by responsibility (SRP): **Extract class** |
| **Duplicated code** | The same logic in several places | Extract function, or parameterise |
| **Magic numbers and strings** | `0.9`, `"A"`, `86400` in the middle of logic | Named constants, enums |
| **Long parameter list** | Six or more arguments | Group into a `dataclass` (**parameter object**) |
| **Deep nesting** | Pyramids of `if` and `for` | Early returns, extract function, comprehensions |
| **Feature envy** | A method uses another object's data more than its own | **Move method** to that object |
| **Primitive obsession** | Strings and tuples everywhere for domain ideas (`x[2]`) | Small classes or `dataclass`es |
| **Shotgun surgery** | One change requires small edits in many places | Gather the scattered logic in one place |
| **Dead code and stale comments** | Unused functions, commented-out blocks | Delete (version control remembers it) |
| **Switch/if chains on type** | `if kind == "a": ... elif kind == "b": ...` growing over time | Strategy or polymorphism (OCP) |
| **Global mutable state** | Functions reading and changing module-level variables | Pass data in and out; inject dependencies |

*In data science code* the usual suspects are: a 400-line notebook cell; the same cleaning code copied between notebooks; hard-coded file paths and column names; "magic" thresholds; and results depending on cell execution order (hidden state).

## 4. Design patterns in Python

A **design pattern** is a named, reusable solution to a commonly occurring design problem, popularised by the 1994 book *Design Patterns* (the "Gang of Four", GoF). Their value is **shared vocabulary** ("use a strategy here") more than the code. The Python-specific point: with first-class functions, duck typing and modules, many patterns become much lighter than in Java or C++. Below are four patterns you will meet constantly.

### Strategy: swap an algorithm

**Problem:** several interchangeable ways to do the same job (discounts, scoring rules, sorting criteria), chosen at run time. **Solution:** put each in its own callable and pass it in, instead of an `if` chain inside the caller. This is the open/closed principle in action.

```python
from typing import Callable

Discount = Callable[[float], float]

def no_discount(price): return price
def percent_off(pct): return lambda price: price * (1 - pct / 100)
def flat_off(amount): return lambda price: max(price - amount, 0)

def checkout(price: float, discount: Discount = no_discount) -> float:
    return round(discount(price), 2)

print(checkout(80), checkout(80, percent_off(25)), checkout(80, flat_off(100)))
```

```
80 60.0 0
```

**What just happened:** `checkout` knows nothing about particular discounts; it only calls whatever function it is given. A new discount is a new function, with no edit to `checkout`. In Java this needs an interface and classes; in Python a function *is* the strategy, which is why the "pattern" is only a few lines. (Notice the `flat_off(100)` case: a discount larger than the price is clamped to 0, an edge case worth a test.)

### Factory: create objects without naming the class

**Problem:** the caller should ask for "a mean model" by name (from a config file, say) without importing and constructing concrete classes. **Solution:** a function (the *factory*) maps a name to an object and is the only place that knows the classes.

```python
class Model(ABC):
    @abstractmethod
    def predict(self, x): ...

class MeanModel(Model):
    def predict(self, x): return sum(x) / len(x)

class MaxModel(Model):
    def predict(self, x): return max(x)

_REGISTRY = {"mean": MeanModel, "max": MaxModel}

def make_model(kind: str) -> Model:
    try:
        return _REGISTRY[kind]()
    except KeyError:
        raise ValueError(f"unknown model kind: {kind!r}; choose from {sorted(_REGISTRY)}") from None

print(make_model("mean").predict([1, 2, 6]), make_model("max").predict([1, 2, 6]))
try:
    make_model("median")
except ValueError as e:
    print(e)
```

```
3.0 6
unknown model kind: 'median'; choose from ['max', 'mean']
```

**What just happened:** the config says `"mean"`, the factory returns a `MeanModel`, and the caller uses it through the `Model` interface. Adding a model means adding one class and one dictionary entry. The error message names the bad value and lists the valid ones, which is what a good factory does for its users. Libraries use this everywhere (`scikit-learn` estimators by name, `logging.getLogger`, `open` returning different file types).

### Observer: tell whoever is interested

**Problem:** when something happens (a model finishes training), several unrelated parts must react (save to a registry, send an alert), and the source should not know them. **Solution:** subscribers register callbacks for named events; the source *publishes*. This is the idea behind event systems, GUI callbacks and [message queues](../../10-system-design/01-fundamentals/09_message_queues_and_streaming.md) (system design track).

```python
class EventBus:
    def __init__(self):
        self._subs = {}
    def subscribe(self, event, fn):
        self._subs.setdefault(event, []).append(fn)
    def publish(self, event, payload):
        for fn in self._subs.get(event, []):
            fn(payload)

bus = EventBus()
log = []
bus.subscribe("model_trained", lambda p: log.append(f"registry saved {p['name']}"))
bus.subscribe("model_trained", lambda p: log.append(f"alert: AUC {p['auc']:.2f}"))
bus.publish("model_trained", {"name": "churn-v3", "auc": 0.91})
bus.publish("unknown_event", {})
print(log)
```

```
['registry saved churn-v3', 'alert: AUC 0.91']
```

**What just happened:** one `publish` ran both subscribers in the order they registered, and an event nobody subscribed to was ignored without error. The publisher never mentions the registry or alerting, so each can change or be removed independently. The cost is indirection: when something happens, it is harder to follow *who* reacted; and in real systems you must decide what happens when a subscriber raises an exception or is slow.

### Adapter: make an interface fit

**Problem:** you have code that expects one interface and a class (often third-party or legacy) that provides another, and you cannot or should not change it. **Solution:** wrap it in a small class that translates.

```python
class LegacyCelsiusSensor:
    def read_c(self): return 21.5

class FahrenheitReader(ABC):
    @abstractmethod
    def read_f(self): ...

class CelsiusToFahrenheit(FahrenheitReader):
    def __init__(self, sensor): self._s = sensor
    def read_f(self): return round(self._s.read_c() * 9 / 5 + 32, 1)

print(CelsiusToFahrenheit(LegacyCelsiusSensor()).read_f())
```

```
70.7
```

**What just happened:** 21.5 degrees Celsius is 70.7 degrees Fahrenheit (21.5 × 9 / 5 + 32); the adapter did the conversion so callers that want `read_f()` can use the old sensor unchanged. In data work you write adapters constantly: wrapping a vendor API in your own interface so the rest of the code does not depend on the vendor, or making a custom model class fit scikit-learn's `fit`/`predict` interface.

Other patterns worth knowing by name: **singleton** (one instance; in Python usually just a module-level object, and often a sign of hidden global state), **decorator** (wrap behaviour; Python has `@` syntax built in), **builder**, **command**, **template method**, **iterator** (built into the language) and **repository** (hide how data is stored). The Refactoring Guru catalogue (linked below) explains all of them with diagrams.

```mermaid
flowchart LR
    subgraph S["Strategy"]
        C1["checkout"] --> F1["discount function: swap at run time"]
    end
    subgraph F["Factory"]
        U["caller"] -->|"asks by name"| FA["make_model"]
        FA --> M1["MeanModel"]
        FA --> M2["MaxModel"]
    end
    subgraph O["Observer"]
        P["publisher"] --> SB["subscriber 1"]
        P --> SC["subscriber 2"]
    end
    subgraph A["Adapter"]
        CL["client expecting read_f"] --> AD["adapter"] --> LE["legacy read_c"]
    end
```

*Reading the diagram:* in each pattern an arrow shows **what knows about what**. Strategy and observer let the caller stay ignorant of the details; factory hides which class is built; adapter hides a mismatch. The common thread is **depending on a small interface instead of a concrete class**, which is dependency inversion again.

State, decorator, command with undo, composite and the price of a singleton come in [Patterns in interviews](../../10-system-design/04-low-level-design/02_patterns_in_interviews.ipynb).

## 5. Refactoring: improving structure without changing behaviour

**Refactoring** means restructuring code **without changing what it does**. Fowler's book (the second edition has examples in JavaScript) catalogues dozens of small, named moves such as *extract function*, *rename*, *inline*, *move method*, *replace conditional with polymorphism*. The safe method:

1. **Have tests** that pin the current behaviour ([lesson 08](08_testing_and_quality.md)). No tests? Write **characterisation tests** first: record what the code does *now*, right or wrong, so you can notice changes.
2. **Take tiny steps**, running the tests after each. A step you cannot undo with one commit is too big.
3. **Do not mix refactoring with new features or bug fixes** in the same commit or PR: reviewers ([lesson 07](07_git_and_collaboration.md)) can then see that a refactoring commit changes only structure.
4. **Refactor when you touch the code** ("leave it a little cleaner than you found it"), rather than scheduling a rewrite. Big-bang rewrites usually take longer than planned and lose hidden knowledge.
5. **Stop when it is clean enough.** The goal is the next change being cheap, not perfection.

Refactoring is also how you pay **technical debt**: the future cost created by shortcuts. Debt is sometimes a sensible trade (a prototype to learn something), but like financial debt it accrues interest, in slower changes and more bugs, and should be tracked and repaid deliberately.

## 6. Clean code for data science and ML

Data scientists often write in notebooks, which are excellent for exploring and poor for maintaining. Practices that carry the lessons above into that world:

- **Move reusable logic from notebooks into `.py` modules** with functions and tests; keep notebooks thin (load, call, plot, explain).
- **Prefer pure functions for transformations**: `clean(df) -> df` that returns a new frame is easy to test ([lesson 08](08_testing_and_quality.md)); a function that mutates a global frame in a hidden order is not.
- **No hidden state**: a notebook must run top to bottom in a fresh kernel.
- **Configuration out of code**: paths, thresholds, column names and hyperparameters in a config file or a `dataclass`, not scattered literals.
- **Name columns and features** as domain concepts; avoid `df2`, `df_final`, `tmp`.
- **One responsibility per pipeline step** (load, validate, transform, train, evaluate), each testable alone: SRP for pipelines.
- **Use the tooling**: a formatter and a linter in CI and pre-commit hooks (see the Python packaging and tooling lesson), type hints on public functions, docstrings on the contract.
- **Do not add patterns because you can.** A function and a dictionary solve most problems; reach for a class hierarchy when you have at least two real variants.

## Visualize it

How the principles relate: from the goal, to the heuristics, to the visible symptoms, to the cure.

```mermaid
flowchart TD
    G["Goal: cheap, safe change"] --> RD["Readability: names, small functions"]
    G --> LC["Low coupling and high cohesion: SOLID"]
    G --> SF["Safety net: tests"]
    RD --> SM["Smells: long function, magic numbers, duplication"]
    LC --> SM2["Smells: god class, shotgun surgery, type switches"]
    SM --> RF["Refactor in small steps"]
    SM2 --> RF
    SF --> RF
    RF --> PT["Patterns where they fit: strategy, factory, observer, adapter"]
    RF --> G
```

*Reading the diagram:* everything aims at the goal at the top. Smells are what you *notice*; tests make it *safe* to act; refactoring is the *action*; and patterns are *named destinations* you sometimes arrive at, not the starting point. The loop back to the goal says it is continuous work: every change is a chance to leave the code a little cleaner.

## Common mistakes

- **Cleverness over clarity.** A dense one-liner that impresses nobody next week. Write the boring version; use a comprehension when it is *clearer*, not just shorter.
- **Applying patterns because they exist.** A factory for one class, an interface with one implementation. Wait until there are real variants (YAGNI); in Python prefer functions and dictionaries first.
- **Wrong abstraction from premature DRY.** Merging look-alike code that changes for different reasons ties unrelated features together. Wait for the third repetition and check the two really change together.
- **Comments that restate the code or lie.** `# increment i` helps nobody; stale comments mislead. Make the code say it; comment the *why*.
- **God classes and god notebooks.** One thing that does everything cannot be tested or reused. Split by responsibility.
- **Refactoring without tests.** You cannot tell whether behaviour changed. Write characterisation tests first.
- **Refactoring and feature work in one commit.** Reviewers cannot separate them and bisecting hurts. Do them in separate commits.
- **Inheritance for code reuse.** A subclass inherits everything, including promises it may break (LSP). Prefer composition (hold an object, pass a function) over inheritance unless it is a true "is-a".
- **Hidden dependencies and global state.** Functions that reach for a global database or a config object cannot be tested alone. Pass dependencies in.
- **Rewriting from scratch.** Years of fixes live in the old code. Refactor step by step and replace piece by piece.
- **Obsessing over style.** Tabs versus spaces is not worth review time; adopt a formatter and spend human attention on design.

## Interview corner

**Q1. What is clean code, and how do you recognise it?**

<details><summary>Answer</summary>

Code that other developers can read, understand and change safely. Signs: intention-revealing names, small functions that do one thing, little duplication, clear boundaries between parts, no surprising side effects, and tests that describe behaviour. A simple test: could a new colleague make a typical change without asking the author?
</details>

**Q2. Explain the SOLID principles, briefly.**

<details><summary>Answer</summary>

**S**ingle responsibility: one reason to change. **O**pen/closed: extend behaviour by adding code rather than editing tested code. **L**iskov substitution: subclasses must be usable wherever the parent is, without surprising callers. **I**nterface segregation: small, focused interfaces instead of one large one. **D**ependency inversion: depend on abstractions and inject dependencies, rather than constructing concrete ones inside. Together they make parts easy to change and test independently. They are guidelines, and applying them rigidly can over-engineer a simple program.
</details>

**Q3. What is the difference between DRY and a bad abstraction? When is duplication acceptable?**

<details><summary>Answer</summary>

DRY says each piece of *knowledge* should have a single authoritative place. Code that merely looks similar but changes for different reasons is not the same knowledge; merging it couples unrelated features and leads to flags and special cases in the shared code. Duplication is acceptable until the pattern is clear (the "rule of three") and cheaper than the wrong abstraction.
</details>

**Q4. Show or describe the strategy pattern. How does Python change it?**

<details><summary>Answer</summary>

Strategy puts interchangeable algorithms behind a common interface so the caller picks one at run time, replacing an `if/elif` chain and following open/closed. In Java it means an interface plus classes; in Python, functions are first-class objects, so a strategy can simply be a function (or a lambda) passed as an argument: `checkout(price, discount=percent_off(25))`. Use a class only when the strategy needs state or several methods.
</details>

**Q5. What is a code smell? Name three and the refactorings that fix them.**

<details><summary>Answer</summary>

A smell is a surface symptom suggesting a deeper design problem; it prompts investigation but is not itself a bug. Examples: a **long function** (extract function), **duplicated code** (extract function or parameterise), **magic numbers** (named constants), a **type-switch chain** (strategy or polymorphism), a **long parameter list** (parameter object such as a dataclass), a **god class** (extract class by responsibility).
</details>

**Q6. How do you refactor code that has no tests?**

<details><summary>Answer</summary>

First add **characterisation tests** that capture its current behaviour for representative and edge inputs (even if that behaviour looks odd), in the smallest seams you can find. Then make tiny refactoring steps, running the tests after each, with no behaviour changes mixed in. Commit often so a bad step is easy to undo. If the code is too tangled to test, make the smallest safe change that creates a seam (for example extract the logic into a function with explicit inputs), then test that.
</details>

**Q7. Why is dependency injection useful for testing?**

<details><summary>Answer</summary>

Because a class that receives its collaborators (a store, a clock, an HTTP client) can be given a fake or stub in a test, and the real one in production, with no patching tricks. It makes dependencies explicit and loosely coupled, which is the practical form of the dependency inversion principle.
</details>

**Q8. Situational: a colleague's pull request is a 600-line function that works. How do you review it?**

<details><summary>Answer</summary>

Start with what is good and with correctness (does it work, are there tests?). Then explain the maintainability risk in concrete terms: where I got lost, which parts changed for different reasons. Suggest specific extractions rather than "rewrite it": name the 3 to 5 steps the function performs and propose splitting along those lines, with a test at each seam. Agree what must change before merge (blocking) and what can follow in a refactoring PR (non-blocking), so we neither block delivery for style nor accept a debt nobody schedules.
</details>

## Exercises

Run the code in a scratch folder where an exercise asks for code; each has a model answer.

### Exercise 1 — rename it (easy)

Improve the names and remove the magic numbers: `def f(l, x): return [i for i in l if i[1] > 18 and i[2] == x]` where `l` is a list of `(name, age, country)` tuples.

<details><summary>Solution</summary>

```python
ADULT_AGE = 18

def adults_in_country(people, country):
    return [p for p in people if p.age > ADULT_AGE and p.country == country]
```

(Better still, `people` holds a `Person` dataclass instead of tuples, which also removes the `[1]` and `[2]` positional access: primitive obsession.) Note that the original used `> 18`, so strictly it means "older than 18"; the rename must not silently change that. If the real rule is "18 or over", that is a bug fix and belongs in a separate commit.
</details>

### Exercise 2 — name the principle (easy)

Which SOLID principle does each violate? (a) A `ReportGenerator` that queries the database, calculates, draws charts and sends e-mail. (b) Adding a new payment type means editing a 60-line `if/elif` in `pay()`. (c) `ReadOnlyFile(File)` whose `write()` raises an error although `File` promises to write. (d) `Trainer.__init__` calls `psycopg2.connect(...)` directly.

<details><summary>Solution</summary>

(a) Single responsibility. (b) Open/closed. (c) Liskov substitution (a subclass that cannot honour the parent's contract). (d) Dependency inversion (a hard-wired concrete dependency; inject a store or connection instead).
</details>

### Exercise 3 — write a strategy (medium)

Write `shipping_cost(weight_kg, rule)` where `rule` is a function. Provide the rules `standard()` (5 plus 2 per kg), `express()` (12 plus 3 per kg) and `free_over(threshold, fallback)` (0 when the weight is at least the threshold, otherwise the fallback rule's cost). Show the cost of a 4 kg parcel under each, with the threshold 3.

<details><summary>Solution</summary>

```python
def standard():          return lambda kg: 5 + 2 * kg
def express():           return lambda kg: 12 + 3 * kg
def free_over(threshold, fallback):
    return lambda kg: 0 if kg >= threshold else fallback(kg)

def shipping_cost(weight_kg, rule):
    return rule(weight_kg)

print(shipping_cost(4, standard()), shipping_cost(4, express()), shipping_cost(4, free_over(3, standard())))
# 13 24 0
```

A new rule is a new function; `shipping_cost` never changes (open/closed), and `free_over` shows rules composing.
</details>

### Exercise 4 — smell hunt (medium)

List four smells in this snippet and one refactoring for each: a 90-line `main()` in a notebook that reads `/home/me/data.csv`, drops rows where `col7` is null, multiplies `col3` by `1.19`, trains a model with `n_estimators=137` and prints one accuracy number; the cleaning code is copied into a second notebook.

<details><summary>Solution</summary>

Long function: extract `load`, `clean`, `add_tax`, `train`, `evaluate`. Hard-coded path: move to configuration or a parameter. Magic numbers and cryptic names (`col3`, `1.19`, `137`): named constants and domain column names (`price`, `VAT_FACTOR`), hyperparameters in config. Duplicated code across notebooks: one `clean()` function in a shared module with tests, imported by both. Also: no tests and a single unexplained metric; add a baseline comparison and a validation test (lessons 06 and 08).
</details>

### Exercise 5 — adapter (hard)

A vendor client has `Vendor.send_sms(number: str, body: str) -> int` (returns a status code, 200 meaning success). Your code expects an object with `notify(user, message) -> bool` where `user` has `.phone`. Write the adapter, and use a fake vendor in a check.

<details><summary>Solution</summary>

```python
class VendorSmsNotifier:
    def __init__(self, vendor):
        self._vendor = vendor
    def notify(self, user, message):
        return self._vendor.send_sms(user.phone, message) == 200

class FakeVendor:
    def __init__(self): self.sent = []
    def send_sms(self, number, body):
        self.sent.append((number, body)); return 200

class User:
    phone = "+10000000"

fake = FakeVendor()
assert VendorSmsNotifier(fake).notify(User(), "hi") is True
assert fake.sent == [("+10000000", "hi")]
```

The rest of your code depends only on `notify`, so switching vendors means writing another adapter. The fake vendor shows why the dependency is passed in rather than created inside.
</details>

### Exercise 6 — plan a safe refactoring (hard)

A 300-line pricing module has no tests, is used by three services, and contains a nested `if` of 12 branches. You have a week. Write the plan.

<details><summary>Solution</summary>

Day 1: read it, list inputs and outputs, and capture real production-like inputs. Days 1 to 2: write **characterisation tests** that record current outputs for a broad set of inputs, including every branch of the nested `if` and edge cases (zero, negative, missing); confirm each branch is exercised (coverage, used as a flashlight). Days 2 to 4: tiny refactorings with tests after each step, one commit each: rename, extract functions for each pricing rule, replace the nested `if` with rule functions chosen by a table (strategy), no behaviour changes. Day 5: review with the services' owners, run old and new implementations side by side on real inputs (shadow comparison) and look for differences; release behind a feature flag with fast rollback ([lesson 09](09_ci_cd_and_devops.md)). Any bugs found along the way go to separate tickets and separate commits.
</details>

## Recap

- Code is read more than written; **optimise for the next change**: clear names, small single-purpose functions, pure where possible.
- **SOLID**: single responsibility, open/closed, Liskov substitution, interface segregation, dependency inversion; **DRY**, **KISS**, **YAGNI** keep it honest and simple.
- **Smells** (long function, duplication, magic numbers, god class, type switches) are prompts to look; each has a named refactoring.
- **Patterns** are shared vocabulary: **strategy** (swap an algorithm), **factory** (create by name), **observer** (publish and subscribe), **adapter** (make an interface fit). In Python a function or a dictionary often replaces the class machinery.
- **Refactor** with tests, in tiny steps, separate from features; use characterisation tests when none exist.
- Prefer **composition over inheritance**, and **inject dependencies** so code can be tested alone.
- Apply the same discipline to notebooks and ML pipelines: modules, pure functions, config out of code, no hidden state.

## Go deeper

- [Refactoring Guru — Design patterns](https://refactoring.guru/design-patterns) — every GoF pattern explained with diagrams and code, including Python examples.
- [Refactoring Guru — Code smells](https://refactoring.guru/refactoring/smells) — a catalogue of smells with the refactorings that remove them.
- [Martin Fowler — Refactoring](https://martinfowler.com/books/refactoring.html) — the book's page, with its catalogue of refactorings online.
- [PEP 8 — Style Guide for Python Code](https://peps.python.org/pep-0008/) — naming and layout conventions for Python.
- [Software Engineering at Google — Deprecation](https://abseil.io/resources/swe-book/html/ch15.html) — chapter 15 on retiring old code and systems, a large-scale view of keeping a code base healthy.
- [Martin Fowler — Technical Debt](https://martinfowler.com/bliki/TechnicalDebt.html) — the metaphor and why deliberate debt can be sensible.
- [Python Design Patterns (python-patterns.guide)](https://python-patterns.guide/) — Brandon Rhodes' guide to which classic patterns matter in Python and how they change.

**Next:** the math track — start at the [03 · Math README](../../03-math/README.md).
