<!-- kb_id: py-stdlib-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Stdlib & Tooling

**Style:** beginner-detailed · **Count:** 10

pathlib, collections, typing, venv.

### Q1. What is pathlib and why use it?
**Level:** Basic  
**Tags:** pathlib

**Terms to know:**
- **pathlib.Path:** Object-oriented filesystem path API in the standard library.

**Answer:**
Path objects make joining, checking existence, suffixes, and iteration safer and clearer than manual string paths—especially across Windows/Linux.

**Example:**
Path('a')/'b'/'c.csv'

**Self-check:** Convert a string path join to Path.

### Q2. Counter vs defaultdict vs deque?
**Level:** Basic  
**Tags:** collections

**Terms to know:**
- **Counter:** Dict subclass for counting hashables.
- **defaultdict:** Dict that creates missing values via a factory.
- **deque:** Double-ended queue with O(1) append/pop both ends.

**Answer:**
Use Counter for frequencies, defaultdict to avoid KeyError boilerplate, deque for queues/BFS.

**Example:**
Counter('abb').most_common(1) → [('b',2)]

**Self-check:** Implement word counts without Counter, then with.

### Q3. What is a virtual environment?
**Level:** Basic  
**Tags:** venv

**Terms to know:**
- **venv:** Isolated Python environment with its own site-packages.

**Answer:**
Projects need different package versions. venv prevents global pollution and 'works on my machine' dependency clashes.

**Example:**
python -m venv .venv && source .venv/bin/activate

**Self-check:** Why not install everything globally with pip?

### Q4. Why type hints?
**Level:** Intermediate  
**Tags:** typing

**Terms to know:**
- **Type hint:** Optional annotation of expected types for readers/tools.

**Answer:**
Hints document APIs and enable mypy/pyright. They are not enforced at runtime by default.

**Example:**
def f(x: int) -> str: ...

**Self-check:** Annotate Optional[list[int]].

### Q5. What does a dataclass give you?
**Level:** Intermediate  
**Tags:** dataclasses

**Terms to know:**
- **dataclass:** Decorator generating __init__/__repr__/__eq__ for data containers.

**Answer:**
Less boilerplate for plain data objects. Use frozen=True for immutability.

**Example:**
@dataclass class User: id: int; name: str

**Self-check:** When still write a normal class?

### Q6. itertools.groupby caveat?
**Level:** Intermediate  
**Tags:** itertools

**Terms to know:**
- **groupby:** Groups consecutive equal keys — input usually must be sorted by key.

**Answer:**
If data isn't sorted by the group key, groups split incorrectly. Sort first or use other aggregations.

**Example:**
Sort by category then groupby(category)

**Self-check:** What happens if you groupby unsorted keys?

### Q7. requirements.txt vs lock file?
**Level:** Advanced  
**Tags:** packaging

**Terms to know:**
- **Pinning:** Specifying exact versions for reproducibility.

**Answer:**
requirements can be loose (>=). Lock files pin exact transitive versions for reproducible installs—important for prod/DS experiments.

**Example:**
numpy==1.26.4

**Self-check:** Name one lock tool you've heard of.

### Q8. When use deque over list?
**Level:** Intermediate  
**Tags:** deque

**Terms to know:**
- **Amortized complexity:** Average cost over many ops.

**Answer:**
pop(0)/insert(0) on list is O(n). deque left ops are O(1)—use for queues.

**Example:**
BFS queue = deque

**Self-check:** Why is list.pop(0) slow?

### Q9. What is __main__.py / running modules?
**Level:** Intermediate  
**Tags:** modules

**Terms to know:**
- **python -m:** Run a module/package as a script.

**Answer:**
python -m pytest style entry keeps packaging clean. Packages can include __main__.py.

**Example:**
python -m http.server

**Self-check:** Difference vs python file.py?

### Q10. JSON vs pickle for saving data?
**Level:** Advanced  
**Tags:** serialization

**Terms to know:**
- **JSON:** Text interchange format, language-agnostic.
- **pickle:** Python-specific binary object serialization — unsafe with untrusted data.

**Answer:**
Prefer JSON/Parquet for data interchange. Never unpickle untrusted bytes (code execution risk).

**Example:**
json.dumps({{'a':1}})

**Self-check:** Why is pickle dangerous for user uploads?

