<!-- kb_id: py-adv-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Advanced

**Count:** 25 · Basic → Stretch

### Q1. What is a decorator? Implement timing.
**Level:** Intermediate  
**Tags:** decorator  
**Answer:** Wrapper that adds behavior. @f means g=f(g). Use wraps. Time with perf_counter.

**Self-check:** Decorator with arguments?

### Q2. Why functools.wraps?
**Level:** Intermediate  
**Tags:** decorator  
**Answer:** Copies __name__, __doc__, annotations so debugging/tests don’t see 'wrapper'.

**Self-check:** What breaks without it?

### Q3. Decorator factory pattern?
**Level:** Advanced  
**Tags:** decorator  
**Answer:** Outer function takes params, returns actual decorator — `@retry(3)`.

**Self-check:** Code it from memory.

### Q4. Generator vs list?
**Level:** Intermediate  
**Tags:** generator  
**Answer:** Lazy vs eager; constant memory for streams.

**Self-check:** Read 10GB file lines.

### Q5. Iterator protocol?
**Level:** Intermediate  
**Tags:** generator  
**Answer:** __iter__ returns iterator; __next__ raises StopIteration when done.

**Self-check:** Implement countdown iterator class.

### Q6. yield from purpose?
**Level:** Advanced  
**Tags:** generator  
**Answer:** Delegate to subgenerator; propagates send/throw; flattens pipelines.

**Self-check:** Example flattening nested iters.

### Q7. Explain the GIL and implications.
**Level:** Advanced  
**Tags:** gil  
**Answer:** One bytecode thread at a time in CPython. I/O threads OK; CPU needs processes/native.

**Self-check:** Why NumPy can still use multi-core?

### Q8. async/await vs threads?
**Level:** Advanced  
**Tags:** async  
**Answer:** Async: many waiting I/O tasks one thread. Threads: OS scheduling + GIL. Processes: true parallelism.

**Self-check:** When is async a bad fit?

### Q9. What is an event loop?
**Level:** Advanced  
**Tags:** async  
**Answer:** Schedules ready callbacks/coroutines; waits on I/O multiplexers.

**Self-check:** Blocking call inside coroutine impact?

### Q10. Write a context manager that times a block.
**Level:** Intermediate  
**Tags:** context  
**Answer:** Class with __enter__ start clock / __exit__ print elapsed, or contextmanager generator.

**Self-check:** Ensure exceptions still print timing.

### Q11. Describe descriptors and where used.
**Level:** Stretch  
**Tags:** descriptor  
**Answer:** __get__/__set__/__delete__; powers property, bound methods, ORM fields.

**Self-check:** Difference data vs non-data descriptor?

### Q12. What is a metaclass (light)?
**Level:** Stretch  
**Tags:** metaclass  
**Answer:** Class of a class — controls class creation. Rare in DS; appears in frameworks.

**Self-check:** When not to use?

### Q13. How does lru_cache work? Caveats?
**Level:** Intermediate  
**Tags:** cache  
**Answer:** Memoizes by args; args must be hashable; watch memory & purity.

**Self-check:** Why not cache a function with list arg?

### Q14. Race condition example in Python threads?
**Level:** Advanced  
**Tags:** concurrency  
**Answer:** Shared mutable counter without Lock increments lost.

**Self-check:** Fix with Lock or queue.

### Q15. multiprocessing vs threading?
**Level:** Advanced  
**Tags:** mp  
**Answer:** Separate interpreters/memory vs shared memory threads; pick for CPU vs I/O.

**Self-check:** IPC options?

### Q16. When prefer generator expression over listcomp?
**Level:** Intermediate  
**Tags:** genexp  
**Answer:** Single pass aggregate; large N; pipeline to writer.

**Self-check:** Can you len() a genexp?

### Q17. __slots__ + generators + iterators for memory?
**Level:** Stretch  
**Tags:** memory  
**Answer:** Slots reduce instance dicts; generators avoid materializing; iterators stream.

**Self-check:** Design memory-safe CSV filter.

### Q18. What is lambda? Limits?
**Level:** Basic  
**Tags:** lambda  
**Answer:** Anonymous single-expression function. Prefer def for clarity/complexity.

**Self-check:** Sort key example.

### Q19. functools.partial use?
**Level:** Intermediate  
**Tags:** partial  
**Answer:** Freeze some args for callbacks.

**Self-check:** Example with map.

### Q20. gather vs TaskGroup (3.11+)?
**Level:** Advanced  
**Tags:** async  
**Answer:** gather returns results; TaskGroup structured concurrency cancels siblings on error.

**Self-check:** Why structured concurrency?

### Q21. How do extensions release the GIL?
**Level:** Stretch  
**Tags:** gil  
**Answer:** C/Cython code can release around heavy native compute so other threads run.

**Self-check:** Relate to pandas/numpy.

### Q22. Name useful itertools tools.
**Level:** Intermediate  
**Tags:** itertools  
**Answer:** chain, groupby, islice, product, combinations, count, cycle — memory-friendly iteration.

**Self-check:** groupby prerequisite?

### Q23. ParamSpec / Concatenate use in decorators?
**Level:** Advanced  
**Tags:** typing  
**Answer:** Preserve wrapped call signatures under type checkers for generic decorators.

**Self-check:** Why plain Callable[..., Any] is weak?

### Q24. What does yield return to the caller?
**Level:** Basic  
**Tags:** yield  
**Answer:** A generator object; values produced on iteration.

**Self-check:** Next(gen) effect?

### Q25. Classic generator-based coroutines vs async def?
**Level:** Advanced  
**Tags:** coroutine  
**Answer:** send() into generators historically; modern asyncio uses async def native coroutines.

**Self-check:** Which to learn first in 2026?

