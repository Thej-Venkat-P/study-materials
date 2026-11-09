<!-- kb_id: py-fund-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Fundamentals

**Count:** 25 · Basic → Stretch

### Q1. List Python’s built-in scalar and collection types.
**Level:** Basic  
**Tags:** types  
**Answer:** Scalars: int,float,complex,bool,str,NoneType,bytes. Collections: list,tuple,set,frozenset,dict,bytearray,range.

**Self-check:** Which are immutable?

### Q2. Mutable vs immutable with examples.
**Level:** Basic  
**Tags:** mutability  
**Answer:** Mutable change in place (list,dict,set). Immutable create new objects on 'change' (int,str,tuple).

**Self-check:** Why can tuples be dict keys?

### Q3. == vs is?
**Level:** Basic  
**Tags:** eq  
**Answer:** == value equality; is identity (same object). Use is for None.

**Self-check:** When is `a is b` True for ints?

### Q4. What values are falsy?
**Level:** Basic  
**Tags:** truthiness  
**Answer:** None, False, 0, 0.0, empty str/list/dict/set/tuple.

**Self-check:** Is `[0]` truthy?

### Q5. Why is mutable default arg dangerous?
**Level:** Intermediate  
**Tags:** defaults  
**Answer:** Defaults bind once at function definition; shared across calls. Use None sentinel.

**Self-check:** Show bug + fix.

### Q6. Explain LEGB.
**Level:** Intermediate  
**Tags:** scope  
**Answer:** Name lookup: Local, Enclosing functions, Global module, Builtins.

**Self-check:** When use nonlocal?

### Q7. Instance vs class variables.
**Level:** Intermediate  
**Tags:** oop  
**Answer:** Instance on self; class shared across instances — mutating class mutable attr leaks across instances.

**Self-check:** Demonstrate the leak.

### Q8. `__init__` vs `__new__`?
**Level:** Intermediate  
**Tags:** oop  
**Answer:** __new__ constructs instance; __init__ initializes. Immutable subclassing sometimes overrides __new__.

**Self-check:** Which do you write 99% of time?

### Q9. try/except/else/finally roles?
**Level:** Intermediate  
**Tags:** exceptions  
**Answer:** except handles; else runs if no exception; finally always for cleanup.

**Self-check:** Where put file.close without context manager?

### Q10. List vs generator expression?
**Level:** Intermediate  
**Tags:** comprehension  
**Answer:** List materializes; genexp lazy — memory efficient.

**Self-check:** Sum of squares of 10M numbers — which?

### Q11. What makes an object hashable?
**Level:** Advanced  
**Tags:** hash  
**Answer:** Hashable ⇒ defines __hash__ and __eq__ stably; mutables usually unhashable so dict keys don’t break.

**Self-check:** Can a tuple of lists be a dict key?

### Q12. Shallow vs deep copy?
**Level:** Advanced  
**Tags:** copy  
**Answer:** Shallow copies top object but nested refs shared; deep recursively copies.

**Self-check:** When does shallow bite?

### Q13. What is `__slots__`?
**Level:** Advanced  
**Tags:** slots  
**Answer:** Restricts attributes; saves memory; disables default __dict__ unless included.

**Self-check:** When use in DS code?

### Q14. What is MRO?
**Level:** Advanced  
**Tags:** mro  
**Answer:** Method Resolution Order — C3 linearization for multiple inheritance; see Class.__mro__.

**Self-check:** diamond problem?

### Q15. How does CPython GC work at high level?
**Level:** Stretch  
**Tags:** gc  
**Answer:** Refcounting + cyclic GC for reference cycles. Del/zero ref frees promptly otherwise.

**Self-check:** Implication for closing files?

### Q16. Are strings mutable? How to 'modify'?
**Level:** Basic  
**Tags:** strings  
**Answer:** Immutable; build new via concat/join/f-strings. Prefer join for many pieces.

**Self-check:** Why s[0]='a' fails?

### Q17. Negative indexing?
**Level:** Basic  
**Tags:** indexing  
**Answer:** s[-1] last element; slices s[a:b] half-open.

**Self-check:** What is s[::-1]?

### Q18. *args and **kwargs?
**Level:** Intermediate  
**Tags:** args  
**Answer:** Var positional and keyword args for flexible APIs / wrappers.

**Self-check:** Write a decorator-friendly signature.

### Q19. Why type hints?
**Level:** Intermediate  
**Tags:** typing  
**Answer:** Docs + static checking; not enforced at runtime by default.

**Self-check:** Annotate Optional[List[int]].

### Q20. What is a context manager?
**Level:** Intermediate  
**Tags:** context  
**Answer:** Objects with __enter__/__exit__ (or @contextmanager) for setup/cleanup — with open() as f.

**Self-check:** Why better than manual close?

### Q21. Property as descriptor?
**Level:** Advanced  
**Tags:** descriptor  
**Answer:** @property uses descriptor protocol __get__/__set__ to manage attribute access.

**Self-check:** Write a validated temperature property.

### Q22. What does `if __name__ == '__main__'` do?
**Level:** Basic  
**Tags:** modules  
**Answer:** Runs block only when file executed as script, not on import.

**Self-check:** Why matters for libraries?

### Q23. Iterator vs iterable?
**Level:** Intermediate  
**Tags:** iter  
**Answer:** Iterable has __iter__; iterator has __next__ and is one-shot. for-loop calls iter().

**Self-check:** Can you iterate a list twice? an iterator?

### Q24. What do dataclasses buy you?
**Level:** Advanced  
**Tags:** dataclass  
**Answer:** Auto __init__/__repr__/__eq__ for data containers; frozen=True for immutability.

**Self-check:** When still write a full class?

### Q25. Common Python performance pitfalls?
**Level:** Stretch  
**Tags:** perf  
**Answer:** Python loops vs vectorization; repeated concat; overusing apply; global lookups in hot loops; wrong data structure.

**Self-check:** Profile tool name?

