<!-- kb_id: py-adv-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Advanced

**Style:** beginner-detailed · **Count:** 10

Decorators, generators, GIL, async.

### Q1. What is a decorator?
**Level:** Basic  
**Tags:** decorator

**Terms to know:**
- **Decorator:** Callable wrapping another callable.
- **Syntactic sugar:** @dec above def.

**Answer:**
Adds behavior (logging, timing, cache) without rewriting the function body. Preserve metadata with functools.wraps.

**Example:**
@timer def f(): ...

**Self-check:** Order of stacked decorators?

### Q2. Generator vs list?
**Level:** Basic  
**Tags:** gen

**Terms to know:**
- **Generator:** Lazy iterator via yield.
- **Iterator protocol:** __iter__/__next__.

**Answer:**
Generators compute on demand—great for streams/large data; lists materialize everything.

**Example:**
(x*x for x in range(10**9))

**Self-check:** When list better?

### Q3. What is the GIL?
**Level:** Intermediate  
**Tags:** gil

**Terms to know:**
- **GIL:** Global Interpreter Lock—one bytecode thread at a time in CPython.

**Answer:**
CPU-bound threads don't parallelize well; use multiprocessing/native extensions. I/O-bound threads still help.

**Example:**
numpy releases GIL often

**Self-check:** Async vs threads?

### Q4. async/await purpose?
**Level:** Intermediate  
**Tags:** async

**Terms to know:**
- **Event loop:** Schedules coroutines.
- **Awaitable:** Object you can await.

**Answer:**
Concurrency for many waiting I/O tasks in one thread—not automatic CPU parallelism.

**Example:**
aiohttp many GETs

**Self-check:** When not use async?

### Q5. Context manager why?
**Level:** Basic  
**Tags:** with

**Terms to know:**
- **Context manager:** __enter__/__exit__ or contextlib.
- **with:** Ensures cleanup.

**Answer:**
Guarantees release of files/locks/connections even on exceptions.

**Example:**
with open(path) as f:

**Self-check:** contextlib.contextmanager?

### Q6. Iterator vs iterable?
**Level:** Basic  
**Tags:** iter

**Terms to know:**
- **Iterable:** Can produce an iterator (iter()).
- **Iterator:** Object with __next__.

**Answer:**
for x in xs uses iter(xs). Generators are iterators.

**Example:**
iter([1,2])

**Self-check:** Exhausted iterator?

### Q7. closures and late binding?
**Level:** Advanced  
**Tags:** closure

**Terms to know:**
- **Closure:** Inner function capturing outer vars.
- **Late binding:** Looks up vars at call time.

**Answer:**
Classic bug: lambdas in a loop all see final i—fix with default args.

**Example:**
funcs=[lambda i=i: i for i in range(3)]

**Self-check:** Why default arg works?

### Q8. multiprocessing vs threading?
**Level:** Intermediate  
**Tags:** mp

**Terms to know:**
- **Process:** Separate memory space.
- **Thread:** Shared memory.

**Answer:**
CPU-bound → processes; I/O-bound → threads/async. Processes avoid GIL but cost IPC.

**Example:**
ProcessPoolExecutor map

**Self-check:** Shared memory options?

### Q9. When use slots?
**Level:** Advanced  
**Tags:** slots

**Terms to know:**
- **__slots__:** Declares fixed attributes; can save memory.

**Answer:**
Many small objects—reduce __dict__ overhead; less flexibility.

**Example:**
class Point: __slots__=('x','y')

**Self-check:** Inheritance caveat?

### Q10. Structured concurrency idea?
**Level:** Advanced  
**Tags:** async

**Terms to know:**
- **TaskGroup:** Manage related tasks together (3.11+).

**Answer:**
Start child tasks as a group; cancel/cleanup together—safer than fire-and-forget.

**Example:**
asyncio.TaskGroup

**Self-check:** Orphan task risk?

