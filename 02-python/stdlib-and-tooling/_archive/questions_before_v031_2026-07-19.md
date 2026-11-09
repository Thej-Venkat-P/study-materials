<!-- kb_id: py-stdlib-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python Stdlib
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**
Cover answers, then use Self-check. Add new Qs at the bottom (append-only preferred).

### Q1. What is `Counter` / `defaultdict` / `deque` useful for?
**Level:** Basic  
**Tags:** collections  
**Answer:** Counter: frequencies. defaultdict: auto-init missing keys. deque: O(1) append/pop both ends.

**Self-check:** Top-k frequent words with Counter.

### Q2. Why use type hints?
**Level:** Intermediate  
**Tags:** typing  
**Answer:** Documentation, editor/CI checks (mypy/pyright), clearer APIs — ignored at runtime unless tools enforce.

**Self-check:** Annotate a function returning Optional[dict].
