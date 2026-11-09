<!-- kb_id: py-fund-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Fundamentals
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**
Cover answers, then use Self-check. Add new Qs at the bottom (append-only preferred).

### Q1. What are mutable and immutable types in Python? Give examples.
**Level:** Basic  
**Tags:** types, mutability  
**Answer:** Mutable objects can change value in place (list, dict, set). Immutable cannot (int, float, str, tuple, frozenset). Operations that 'change' immutables rebind names to new objects.

**Self-check:** List 5 of each without looking.

### Q2. List vs tuple — when do you use each?
**Level:** Basic  
**Tags:** list vs tuple  
**Answer:** List for growable/changeable sequences. Tuple for fixed records, dict keys (if elements hashable), slightly more memory-efficient / intent-signaling immutability.

**Self-check:** Why can tuples be dict keys but lists cannot?

### Q3. Why is `def f(x=[])` dangerous?
**Level:** Intermediate  
**Tags:** defaults, gotchas  
**Answer:** Default args are evaluated once at function definition. The same list is reused across calls, leaking state. Use `None` and create a new list inside.

**Self-check:** Write a failing example from memory.

### Q4. Explain `__init__` vs `__new__`. Difference between class and instance variables.
**Level:** Intermediate  
**Tags:** OOP  
**Answer:** `__new__` creates the instance; `__init__` initializes it. Class vars shared across instances; instance vars per object (`self.x`).

**Self-check:** Show a class-var mutation bug.

### Q5. What is the difference between `==` and `is`?
**Level:** Advanced  
**Tags:** memory, identity  
**Answer:** `==` equality of value (via `__eq__`); `is` identity (same object / same `id`). Prefer `is` for `None` singleton checks.

**Self-check:** When can `is` be True for small ints unexpectedly?


<!-- Superseded 2026-07-19 -->
