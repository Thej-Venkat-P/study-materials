<!-- kb_id: py-adv-v3 | version: 3.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Advanced

**Style:** beginner-detailed (define → explain → example) · **Count:** 5

Decorators, generators, GIL, async, context managers.

### Q1. What is a decorator? Explain like I never heard of it.
**Level:** Intermediate  
**Tags:** decorators

**Terms to know:**
- **Decorator:** A callable that takes a function and returns a new function wrapping it, adding behavior.
- **Syntactic sugar:** @decorator above a function means func = decorator(func).
- **functools.wraps:** Helper that copies the original function's metadata onto the wrapper.

**Answer:**
Imagine you want timing, logging, or permission checks around many functions without editing each body. A decorator wraps the original function: when someone calls it, the wrapper runs first, then calls the original, then maybe does something after. @timer above def f is the same as f = timer(f). Always use functools.wraps so __name__ and help() still show the original function.

**Example:**
A @login_required decorator on a web view checks auth before calling the view.

**Self-check:** Write a decorator that prints 'start' and 'end' around a function call.

### Q2. What is a generator and why use one?
**Level:** Intermediate  
**Tags:** generators

**Terms to know:**
- **Generator:** A function that uses yield to produce a sequence lazily, one value at a time.
- **Lazy evaluation:** Compute values on demand instead of all at once.

**Answer:**
A normal function returns once. A generator function yields multiple times, pausing between values. Callers iterate it. This saves memory for large or infinite streams (file lines, data pipelines) compared to building a giant list.

**Example:**
def count(): n=0
 while True: yield n; n+=1

**Self-check:** When would a list comprehension be better than a generator?

### Q3. What is the GIL?
**Level:** Advanced  
**Tags:** gil

**Terms to know:**
- **GIL:** Global Interpreter Lock in CPython — only one thread executes Python bytecode at a time.
- **CPU-bound:** Work limited by processor computation.
- **I/O-bound:** Work limited by waiting on network/disk.

**Answer:**
In CPython, the GIL means threads don't speed up pure-Python CPU math. Threads still help when waiting on I/O (network, disk) because a waiting thread releases the GIL. For CPU parallelism use multiprocessing, or libraries like NumPy that do heavy work in C and can release the GIL. asyncio is another model for many waiting I/O tasks on one thread.

**Example:**
Downloading 50 URLs: threads/async help. Computing prime factors in pure Python: processes help more.

**Self-check:** Would you use threads to parallelize a pure-Python nested loop over 10M items? Why?

### Q4. async/await in plain English?
**Level:** Advanced  
**Tags:** async

**Terms to know:**
- **Coroutine:** A function declared with async def that can pause at await.
- **Event loop:** Scheduler that runs coroutines and resumes them when I/O is ready.

**Answer:**
async/await lets one thread juggle many waiting tasks without creating an OS thread per task. When you await a network call, the function pauses and the event loop runs other work. Don't call blocking sleep/requests inside async code without an executor—or you'll freeze the loop.

**Example:**
Many concurrent API calls with httpx/aiohttp.

**Self-check:** What goes wrong if you time.sleep(5) inside an async def?

### Q5. What is a context manager?
**Level:** Intermediate  
**Tags:** context

**Terms to know:**
- **Context manager:** Object for with-statements providing setup and guaranteed cleanup.
- **with statement:** Syntax that calls __enter__ then __exit__ even if errors occur.

**Answer:**
Resource cleanup is easy to forget when errors happen. Context managers automate it: files close, locks release, DB transactions end. Implement via __enter__/__exit__ or contextlib.contextmanager generator.

**Example:**
with open(path) as f: data = f.read()

**Self-check:** Write a timing context manager that prints elapsed seconds.

