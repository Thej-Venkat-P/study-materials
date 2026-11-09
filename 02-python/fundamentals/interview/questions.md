<!-- kb_id: py-fund-interview | version: 4.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Fundamentals

**Style:** beginner-detailed · **Count:** 20

Aligned to chapters 01–06: types, control flow, functions/scope, mutability, OOP, exceptions/modules.

### Q1. What are mutable and immutable types in Python?
**Level:** Basic  
**Tags:** mutability

**Terms to know:**
- **Mutable object:** Contents can change in place; same id().
- **Immutable object:** Cannot change in place; 'changes' create a new object.
- **Identity (id):** Object's unique identity in this process.

**Answer:**
Mutability asks whether you can change contents without making a new object. Lists/dicts/sets are mutable; int/float/str/tuple are immutable. Matters for aliasing bugs, dict keys (hashable), and mutable defaults.

**Example:**
a=[1,2]; b=a; b.append(3)  # a also changes
s='hi'; s=s+'!'  # new string

**Self-check:** Why can a tuple be a dict key but a list cannot?

### Q2. Why is `def f(x=[])` dangerous?
**Level:** Intermediate  
**Tags:** defaults

**Terms to know:**
- **Default argument:** Value used when caller omits the argument.
- **Definition time:** Defaults evaluated once when the function is created.

**Answer:**
Defaults are evaluated once at definition. A mutable default is shared across calls, so data leaks. Use None as sentinel and create a new list inside.

**Example:**
bad appends accumulate; good uses if x is None: x=[]

**Self-check:** Rewrite a buggy default-dict accumulator safely.

### Q3. What is the difference between `==` and `is`?
**Level:** Basic  
**Tags:** equality

**Terms to know:**
- **==:** Value equality via __eq__.
- **is:** Identity — same object.

**Answer:**
Use == for values; is for identity, especially `is None`. Equal lists can be == True but is False.

**Example:**
a=[1]; b=[1]; a==b True; a is b False

**Self-check:** When would two names have is True?

### Q4. Explain LEGB scope rules.
**Level:** Intermediate  
**Tags:** scope

**Terms to know:**
- **Scope:** Where a name is visible.
- **LEGB:** Local → Enclosing → Global → Built-in.

**Answer:**
Python searches names in LEGB order. Assignment makes a name local unless global/nonlocal. Explains UnboundLocalError when you assign later but read earlier.

**Example:**
Nested fn uses nonlocal to assign to enclosing var

**Self-check:** What does UnboundLocalError usually mean?

### Q5. What is a class vs an instance? Instance vs class attributes?
**Level:** Intermediate  
**Tags:** oop

**Terms to know:**
- **Class:** Blueprint.
- **Instance:** Concrete object.
- **Instance attribute:** On self.
- **Class attribute:** Shared on the class.

**Answer:**
Instances hold per-object state on self. Class attributes are shared — mutable class attrs leak across instances. Set mutables in __init__.

**Example:**
class T: shared=[]; def __init__(self): self.own=[]

**Self-check:** Show class-level list leak.

### Q6. What are *args and **kwargs?
**Level:** Intermediate  
**Tags:** functions

**Terms to know:**
- ***args:** Extra positional args as tuple.
- ****kwargs:** Extra keyword args as dict.

**Answer:**
Flexible signatures for wrappers/forwarding. Order: normals, *args, keyword-only, **kwargs.

**Example:**
def f(a, *args, **kwargs): ...

**Self-check:** Write a wrapper that logs then calls another function.

### Q7. List vs tuple — when each?
**Level:** Basic  
**Tags:** collections

**Terms to know:**
- **List:** Mutable ordered sequence.
- **Tuple:** Immutable ordered sequence.

**Answer:**
Lists grow/change; tuples for fixed records, dict keys (if elements hashable), signaling immutability.

**Example:**
Point (x,y) tuple; cart items list

**Self-check:** Can a tuple containing a list be a dict key?

### Q8. How do exceptions work? try/except/else/finally?
**Level:** Basic  
**Tags:** exceptions

**Terms to know:**
- **Exception:** Error object interrupting flow.
- **finally:** Always runs — cleanup.

**Answer:**
try risky code; except specific types; else if no error; finally always. Prefer specific except over bare except.

**Example:**
open with try/finally or with

**Self-check:** Why is bare except harmful?

### Q9. What is a comprehension?
**Level:** Basic  
**Tags:** comprehensions

**Terms to know:**
- **List comprehension:** Compact loop+filter building a list.

**Answer:**
Clear map/filter for lists/dicts/sets; generator expressions are lazy. Prefer loops when logic is complex.

**Example:**
[x*x for x in range(5) if x%2==0] → [0,4,16]

**Self-check:** Rewrite word-length dict as comprehension.

### Q10. What does `if __name__ == '__main__'` do?
**Level:** Basic  
**Tags:** modules

**Terms to know:**
- **__name__:** '__main__' when run as script; module name when imported.

**Answer:**
Lets a file be library + program. Demo code under the guard won't run on import.

**Example:**
Put main() under the guard

**Self-check:** What if another file imports yours without the guard?

### Q11. What is aliasing? How do copy and deepcopy differ?
**Level:** Intermediate  
**Tags:** aliasing

**Terms to know:**
- **Aliasing:** Two names → one object.
- **Shallow copy:** New outer container; nested objects shared.
- **Deep copy:** Recursive independent clone.

**Answer:**
b=a aliases. a.copy() shallow. copy.deepcopy for nested independence.

**Example:**
Nested list shallow-copy mutate inner → original changes

**Self-check:** When is shallow copy enough?

### Q12. Explain truthy vs falsy values.
**Level:** Basic  
**Tags:** bool

**Terms to know:**
- **Truthy/falsy:** How objects behave in if/while.

**Answer:**
Falsy: None, False, 0, empty containers/strings. '0' and [0] are truthy — common gotcha.

**Example:**
if items: process(items)

**Self-check:** Is '0' falsy?

### Q13. What are @property, @staticmethod, and @classmethod?
**Level:** Intermediate  
**Tags:** decorators-oop

**Terms to know:**
- **property:** Attribute-like access with logic/validation.
- **staticmethod:** No self/cls.
- **classmethod:** Receives cls — alt constructors.

**Answer:**
property for validated fields; classmethod for from_fahrenheit-style constructors; staticmethod for namespaced helpers.

**Example:**
Celsius.temp setter rejects < -273.15

**Self-check:** When prefer property over a get_temp method?

### Q14. What is inheritance and super()?
**Level:** Intermediate  
**Tags:** inheritance

**Terms to know:**
- **Inheritance:** Child extends parent.
- **super():** Call next method in MRO.

**Answer:**
Reuse/override parent behavior. super().__init__ initializes parent state. Prefer composition when 'has-a' fits better than 'is-a'.

**Example:**
Cat(Animal) calling super().__init__(name)

**Self-check:** Name one risk of deep inheritance trees.

### Q15. How do you iterate dicts safely and clearly?
**Level:** Basic  
**Tags:** iteration

**Terms to know:**
- **items():** Yields (key, value) pairs.
- **enumerate:** Index + value.

**Answer:**
for k in d iterates keys; use .items() for pairs; enumerate for indices. Avoid mutating a list while iterating it.

**Example:**
for k,v in d.items(): ...

**Self-check:** What does zip(..., strict=True) buy you?

### Q16. What is EAFP vs LBYL?
**Level:** Advanced  
**Tags:** style

**Terms to know:**
- **EAFP:** Try and handle exceptions.
- **LBYL:** Check before acting.

**Answer:**
Python often prefers EAFP for duck typing. LBYL when failures are expected and cheap to check. with handles cleanup better than manual finally in many cases.

**Example:**
d[k] in try/except KeyError vs if k in d

**Self-check:** When is LBYL clearer?

### Q17. How do modules, packages, and venvs fit together?
**Level:** Intermediate  
**Tags:** packaging

**Terms to know:**
- **Module:** .py file you import.
- **Package:** Importable directory.
- **venv:** Isolated environment for deps.

**Answer:**
import loads modules; packages organize them; venv+pip isolate dependencies (avoid system Python PEP 668 issues).

**Example:**
python -m venv .venv && pip install -r requirements.txt

**Self-check:** Why isolate dependencies?

### Q18. What dunder methods should a small class often implement?
**Level:** Advanced  
**Tags:** dunders

**Terms to know:**
- **__repr__:** Unambiguous debug representation.
- **__eq__:** Value equality.
- **__hash__:** Hash consistent with equality.

**Answer:**
__init__ plus __repr__/__str__/__eq__; add __hash__ only if immutable and eq-consistent. __len__/__getitem__ for container-like types.

**Example:**
Point with __repr__ and __eq__

**Self-check:** What happens if __eq__ and __hash__ disagree?

### Q19. Show a late-binding closure bug and fix.
**Level:** Advanced  
**Tags:** closures

**Terms to know:**
- **Closure:** Inner function capturing enclosing vars.
- **Late binding:** Looks up variables at call time.

**Answer:**
lambdas in a loop all see the final i. Fix with default arg lambda i=i: i or functools.partial.

**Example:**
funcs=[lambda i=i: i for i in range(3)]

**Self-check:** Why does the default-arg fix work?

### Q20. Walk through designing BankAccount with validation.
**Level:** Intermediate  
**Tags:** design

**Terms to know:**
- **Encapsulation:** Hide _balance; expose property.
- **Invariant:** Balance never negative from withdraw.

**Answer:**
Store owner + balance; property for read; deposit/withdraw validate amounts and funds; raise ValueError with clear messages. Pair with safe_div for exception practice.

**Example:**
See 04_bank_account_practice.py

**Self-check:** Why expose balance via property instead of public attribute?

