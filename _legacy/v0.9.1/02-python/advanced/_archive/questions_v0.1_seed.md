<!-- kb_id: py-adv-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Advanced
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**
Cover answers, then use Self-check. Add new Qs at the bottom (append-only preferred).

### Q1. What is a decorator? Implement a simple timing decorator.
**Level:** Intermediate  
**Tags:** decorators  
**Answer:** A callable that wraps another callable to add behavior. `@f` means `g = f(g)`. Use `functools.wraps`. (See lessons/01_decorators_and_generators.py.)

**Self-check:** Write a decorator that takes an argument.

### Q2. Generators vs list comprehensions?
**Level:** Intermediate  
**Tags:** generators  
**Answer:** List comps materialize all results in memory. Generators (`yield` / genexp) produce lazily — better for large/infinite streams.

**Self-check:** Implement a generator that yields Fibonacci numbers.

### Q3. What is the GIL? Implications for CPU-bound vs I/O-bound threads?
**Level:** Advanced  
**Tags:** GIL  
**Answer:** Global Interpreter Lock: one thread executes Python bytecode at a time in CPython. Threads help I/O concurrency; CPU-bound needs multiprocessing or native extensions releasing the GIL.

**Self-check:** When would you choose asyncio vs threads vs processes?

### Q4. What problem does `async`/`await` solve?
**Level:** Advanced  
**Tags:** async  
**Answer:** Concurrent I/O on a single thread via an event loop — efficient for many waiting network calls without thread-per-connection overhead.

**Self-check:** Explain blocking a call inside an async function.

### Q5. What is a descriptor?
**Level:** Stretch  
**Tags:** descriptors  
**Answer:** Object defining `__get__`/`__set__`/`__delete__` — powering properties, methods, and ORMs. Interview rarity but signals depth.

**Self-check:** Relate `@property` to the descriptor protocol.


<!-- Superseded 2026-07-19 -->
