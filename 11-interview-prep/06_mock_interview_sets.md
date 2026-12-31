# Mock interview sets — 20 timed rounds, one scoring sheet, three full loops

**11 · Interview preparation · Lesson 06** · ~45 min (without the rounds) · Level: Core · Prerequisites: [progress tracker](07_progress_tracker_template.md) for the mistakes log · updated: 2026-12-30

## What you'll learn

- Run a timed mock interview alone, with a friend who isn't technical, or with a colleague.
- Score every kind of round with the same small sheet.
- Turn a weak score into one hour of work for next week.
- Practise coding, SQL, statistics, ML, deep learning, Gen AI, system design and people questions, each under time pressure.
- Go through a full interview loop for your role before the real one.

## Big picture

An actor doesn't learn a role by reading the script ten times. After the script comes a rehearsal, and at the end a dress rehearsal with costume, light and no second try. A lesson is the script. A mock round is the rehearsal. A full loop is the dress rehearsal.

The step from "I know it" to "I can say it now, aloud, with a clock" is larger than most people expect:

| What you do | What it trains | What it hides |
|---|---|---|
| Read a lesson | understanding | you *recognise* the text, but you can't *produce* it yet |
| Answer a bank question aloud | memory, short clear sentences | no clock, no surprise, you choose the topic |
| **Do a mock round** | thinking while you speak, using the time, reacting to follow-ups | nothing, and that is why it is unpleasant |

This page doesn't explain topics. It takes questions from the [14 question banks](interview.md), adds a clock and an interviewer, and tells you what to do with the result.

```mermaid
flowchart LR
    A["Prepare:<br/>paper, timer,<br/>recording"] --> B["Round:<br/>the clock<br/>never stops"]
    B --> C["Score three rows<br/>at once"]
    C --> D["Open the solutions,<br/>score the last row"]
    D --> E["One line in the<br/>mistakes log"]
    E --> F["Repeat the weak<br/>part in a week"]
```

*Reading the diagram:* the score comes **before** the solutions. If you read them first, you remember a better answer than the one you gave.

## 1. How to run a round

**Five rules for every round**

1. **Speak** from the first minute, also when you are alone and also while you write.
2. **The clock never stops.** Not for the door, not for a crash, not for a quick look at a lesson.
3. **No help.** No search, no autocomplete, no AI assistant. If your real interview allows one of them, practise with exactly that one.
4. **Stop when the time is over**, even in the middle of a sentence.
5. **Write down the score at once**, before you open the solutions.

Each set below has three folded parts. Open the *tasks* when the clock runs. Open the *follow-ups* at the minute that is given. Open the *solutions* after you have scored yourself. A link such as [Databases Q5](../02-core-cs/01-databases/interview.md#1-relational-model-and-sql-basics) leads to the right section of a question bank. Scroll to the number, read the question, and leave its answer closed. That answer is also the solution.

### Alone

- Put your phone on the table and record your voice. Keep a second timer where you can see it.
- Read each task aloud, as an interviewer would. Then answer into the room.
- Use paper or an empty editor.
- Afterwards, listen to five minutes from the middle. You will hear three things that you didn't notice: long silences, sentences without an end, and the moment when you lost the question.
- Delete the recording after you have scored the round.

An AI chat can also play the interviewer and invent follow-ups. It is patient, but it often praises too much, so the score stays your job. Never paste a company's confidential test into it.

### With a friend who isn't technical

Your friend doesn't need to understand the answers. A calm voice, a clock and this script are enough:

| When | The friend says or does |
|---|---|
| Start | "Thanks for coming. We have … minutes. Please think aloud." Then reads the first task, word by word. |
| 20 seconds of silence | "What are you thinking about right now?" |
| Half of the time is over | "We are at half time." |
| An answer seems finished | "What could go wrong with that?" or "Can you say it so that I understand it?" |
| The minute given in the set | Opens the follow-ups and reads them one by one. |
| 5 minutes before the end | "Five more minutes. Please finish your thought and sum up." |
| End | "Thank you, time is over." Really stops. |

The friend never says "right" or "wrong", and never helps. At the end, ask: "Tell me in two sentences what I explained." If that works, your communication was good.

### With a colleague

Your colleague reads the solutions of the set beforehand and may change one fact in the middle of the round. One hint is allowed, because taking a hint well is part of the test. Afterwards **you** score yourself first. Then your colleague names one thing to keep and one thing to change. Swap the roles the next time: you learn a lot from the other side of the table.

## 2. One scoring sheet for every round

Give 0 to 3 points per row. If a round has several questions, score the round as a whole.

| | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| **Understanding** | solved another problem than the one asked | right problem, but an important assumption stayed unspoken | repeated the task, asked the one or two questions that matter, named special cases | also found what makes this task difficult, and agreed what to leave out |
| **Approach** | no plan, only attempts | a plan after a hint | a plan before the work, with a reason | compared two ways, named the price of each, and chose |
| **Correctness** | the main result is wrong or missing | the core is right, with a mistake that you didn't notice | right, checked with an example, small slips found by yourself | right and complete, also for the special cases and the follow-ups |
| **Communication** | silent, or nobody could follow | could be followed only with questions | result first, short sentences, thinking aloud | led the talk, used hints, adapted to the listener, summed up |

Score *understanding*, *approach* and *communication* right after the round. Score *correctness* after you have compared your notes with the solutions.

| Result | What it means | What you do |
|---|---|---|
| every row 2 or 3 | passed | take the next set |
| exactly one row with 1 | nearly | work on this row, repeat the round in a week |
| two rows or more with 1, or any 0 | too early | go back to the lessons first, then repeat |

The scale is only for your practice. Companies use their own. For design rounds, the [system design bank](../10-system-design/interview.md#mock-interview-plan) has a more detailed sheet.

**From the score to next week.** Take the **lowest** row. That is your extra hour:

| Lowest row | What usually happened | Next week's hour |
|---|---|---|
| Understanding | you started before the question was clear | take six tasks and do only the first five minutes: repeat, ask, one example. Then stop. |
| Approach | you knew the parts but had no order | take ten tasks and write only the plan and its cost, no solution |
| Correctness | a gap in the topic, or no test at the end | read the lesson that the answer names, solve one of its exercises, answer the same question a week later |
| Communication | silence, or a long speech | give the same answers again, two minutes each, record them, and cut every sentence that nobody needs |

Then write one line into the [mistakes log](07_progress_tracker_template.md#3-the-mistakes-log). Write the cause, not the topic. The dates for the repetition are tomorrow, in a week and in a month. The score itself goes into the [table for mock interviews](07_progress_tracker_template.md#5-mock-interviews-and-applications).

## 3. The sets at a glance

**DS** = Data Scientist, **MLE** = ML Engineer, **AI** = AI/LLM Engineer. *Loop* means: this set belongs to the full loop of your role (section 11). **Don't open it before.** *Train* means: use it in the weeks before. *Extra* is for long preparations. *If needed* means: only if the job ad asks for it.

| Set | Round | Minutes | DS | MLE | AI |
|---|---|---|---|---|---|
| [Set 1](#set-1--phone-screen-python-and-computer-science-30-min) | Phone screen: Python and computer science | 30 | **loop** | **loop** | **loop** |
| [Set 2](#set-2--coding-warm-up-45-min) | Coding warm-up | 45 | train | train | train |
| [Set 3](#set-3--coding-two-medium-problems-45-min) | Coding, two medium problems | 45 | **loop** | **loop** | **loop** |
| [Set 4](#set-4--coding-one-problem-that-grows-45-min) | Coding, one problem that grows | 45 | train | train | **loop** |
| [Set 5](#set-5--coding-one-hard-problem-60-min) | Coding, one hard problem | 60 | – | **loop** | – |
| [Set 6](#set-6--sql-screen-45-min) | SQL screen | 45 | train | extra | extra |
| [Set 7](#set-7--sql-for-analysis-and-questions-about-databases-60-min) | SQL for analysis, and questions about databases | 60 | **loop** | – | – |
| [Set 8](#set-8--statistics-and-ab-testing-60-min) | Statistics and A/B testing | 60 | **loop** | – | – |
| [Set 9](#set-9--working-with-data-45-min) | Working with data | 45 | train | train | extra |
| [Set 10](#set-10--machine-learning-theory-45-min) | Machine learning theory | 45 | **loop** | **loop** | train |
| [Set 11](#set-11--deep-learning-45-min) | Deep learning | 45 | extra | train | train |
| [Set 12](#set-12--generative-ai-45-min) | Generative AI | 45 | train | extra | **loop** |
| [Set 13](#set-13--designing-llm-systems-60-min) | Designing LLM systems | 60 | – | – | **loop** |
| [Set 14](#set-14--system-design-60-min) | System design | 60 | – | train | train |
| [Set 15](#set-15--designing-an-ml-system-60-min) | Designing an ML system | 60 | extra | **loop** | – |
| [Set 16](#set-16--behavioural-45-min) | Behavioural | 45 | **loop** | **loop** | **loop** |
| [Set 17](#set-17--the-hiring-manager-your-project-and-five-situations-45-min) | The hiring manager: your project and five situations | 45 | train | train | train |
| [Set 18](#set-18--rust-45-min) | Rust | 45 | if needed | if needed | if needed |
| [Set 19](#set-19--security-45-min) | Security | 45 | if needed | if needed | train |
| [Set 20](#set-20--go-45-min) | Go | 45 | if needed | if needed | if needed |

No question appears in two sets.

## 4. Phone screen and coding

For the coding sets, open each problem on LeetCode when the clock runs. Write in an empty editor first. Run it only when you would say "I'm done".

### Set 1 — Phone screen: Python and computer science (30 min)

**Goal:** eight short questions in a row, without long pauses.

**Time plan:** 3 min introduction + 24 min questions + 3 min your questions = **30 min**

<details><summary>Tasks: open when the clock runs</summary>

First introduce yourself in 90 seconds: what you do, one result, what you are looking for. Then answer these, 3 minutes each:

1. [Python Q17](../01-python/interview.md#intermediate): `==` and `is`
2. [Python Q19](../01-python/interview.md#intermediate): a surprising default value
3. [Python Q34](../01-python/interview.md#advanced): what does this generator print?
4. [Python Q42](../01-python/interview.md#advanced): the GIL
5. [Python Q50](../01-python/interview.md#data-structures--performance): inside a dict
6. [OS Q39](../02-core-cs/02-operating-systems/interview.md#10-os-for-data-and-ml-engineers): a slow or killed job
7. [Networking Q23](../02-core-cs/03-networking/interview.md#5-http): status codes in pairs
8. [Software engineering Q27](../02-core-cs/04-software-engineering/interview.md#7-git-and-collaboration): merge and rebase

At the end, ask two questions about the team.
</details>

<details><summary>Follow-ups: one directly after the question with this number</summary>

- After 2: "How would you find this mistake in a large code base?"
- After 4: "Your job downloads 5,000 files and then parses them. Threads or processes?"
- After 7: "Which of these answers would you retry automatically?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **A passing answer** starts with the answer itself and adds one reason and one example, in about a minute. For "what does it print?", the output comes first. You may miss one of the eight, if you say so quickly.
- **After 2:** a linter finds it. Ruff has a rule for mutable default arguments (`B006`).
- **After 4:** both, one after the other. Threads for the downloads, because they wait. Processes for the parsing, because it computes.
- **After 7:** 502 and 504, with growing pauses, and only if the request may safely run twice. Not 401 and 403: the same request gets the same answer.
- Lessons: [concurrency](../01-python/03-advanced/08_concurrency_threads_processes_gil.ipynb), [references and copying](../01-python/02-intermediate/01_references_mutability_copying.ipynb)
</details>

### Set 2 — Coding warm-up (45 min)

**Goal:** three easy problems without a stumble, each one tested before you say "done".

**Time plan:** 10 min problem 1 + 10 min problem 2 + 15 min problem 3 + 10 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

1. [724 · Find Pivot Index](https://leetcode.com/problems/find-pivot-index/) (Easy)
2. [219 · Contains Duplicate II](https://leetcode.com/problems/contains-duplicate-ii/) (Easy)
3. [844 · Backspace String Compare](https://leetcode.com/problems/backspace-string-compare/) (Easy)

For each one: repeat the task, name a simple solution with its cost, then write.
</details>

<details><summary>Follow-ups: open at minute 35</summary>

- Problem 2: "The numbers arrive as an endless stream, and k is 1,000. How much memory do you need?"
- Problem 3: "Can you do it with O(1) extra memory?"
- [DSA Q16](../08-dsa/interview.md#basic): which cases do you test?
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

**Patterns:** prefix sums · hash map with the last position · stack.

```python
def pivot_index(nums):
    total, left = sum(nums), 0
    for i, x in enumerate(nums):
        if left == total - left - x:
            return i
        left += x
    return -1


def contains_nearby_duplicate(nums, k):
    last = {}                              # value -> its last position
    for i, x in enumerate(nums):
        if x in last and i - last[x] <= k:
            return True
        last[x] = i
    return False


def backspace_compare(s, t):
    def typed(text):
        stack = []
        for ch in text:
            if ch != "#":
                stack.append(ch)
            elif stack:                    # "#" on empty text does nothing
                stack.pop()
        return stack

    return typed(s) == typed(t)
```

- **A passing answer:** all three run in O(n), and you tested one element, no result, and `#` on empty text.
- **Stream:** the dictionary grows without end. Keep only the last k values in a set, and remove the oldest one at each step: O(k), so about 1,000 values.
- **O(1) memory:** walk through both texts from the back with two pointers, and count the `#` signs that you still have to use up.
- Lessons: [prefix sums](../08-dsa/02_arrays_and_prefix_sums.ipynb), [sliding window](../08-dsa/05_sliding_window.ipynb), [stacks](../08-dsa/09_stacks_queues_and_monotonic_structures.ipynb)
</details>

### Set 3 — Coding, two medium problems (45 min)

**Goal:** see the pattern within five minutes, and explain why the solution is fast enough.

**Time plan:** 18 min problem 1 + 19 min problem 2 + 8 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

1. [1004 · Max Consecutive Ones III](https://leetcode.com/problems/max-consecutive-ones-iii/) (Medium)
2. [695 · Max Area of Island](https://leetcode.com/problems/max-area-of-island/) (Medium)
</details>

<details><summary>Follow-ups: open at minute 37</summary>

- [DSA Q28](../08-dsa/interview.md#intermediate): a loop inside a loop. Use your own solution of problem 1 as the example.
- Problem 2: "The grid has 10,000 × 10,000 cells. What happens to your program?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

**Patterns:** variable sliding window · depth-first search on a grid.

```python
def longest_ones(nums, k):
    left = zeros = best = 0
    for right, x in enumerate(nums):
        zeros += x == 0
        while zeros > k:                   # too many zeros: shrink from the left
            zeros -= nums[left] == 0
            left += 1
        best = max(best, right - left + 1)
    return best


def max_area_of_island(grid):
    rows, cols = len(grid), len(grid[0])
    seen, best = set(), 0
    for start in ((r, c) for r in range(rows) for c in range(cols) if grid[r][c]):
        if start in seen:
            continue
        seen.add(start)
        stack, area = [start], 0
        while stack:
            r, c = stack.pop()
            area += 1
            for nr, nc in ((r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)):
                if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] and (nr, nc) not in seen:
                    seen.add((nr, nc))
                    stack.append((nr, nc))
        best = max(best, area)
    return best
```

- **A passing answer** says what the window guarantees ("at most k zeros inside") before the code, and marks a cell as seen when it is *added*. Costs: O(n), and O(rows × columns).
- **Large grid:** 100 million cells. A recursive solution hits Python's recursion limit. The loop above avoids that, but a Python set with 100 million cells needs more than 10 GB. Mark visited cells in the grid itself if you may change it, or use one byte per cell.
- Lessons: [sliding window](../08-dsa/05_sliding_window.ipynb), [graphs](../08-dsa/14_graphs_fundamentals.ipynb)
</details>

### Set 4 — Coding, one problem that grows (45 min)

**Goal:** stay calm when the interviewer changes the task three times.

**Time plan:** 5 min questions and plan + 20 min solution + 20 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

[1268 · Search Suggestions System](https://leetcode.com/problems/search-suggestions-system/) (Medium)

After the code, say what it costs for n products and a search word of length m.
</details>

<details><summary>Follow-ups: open at minute 25, one every 6 to 7 minutes</summary>

1. "New products arrive every minute, while people are typing. What do you change?"
2. "The three suggestions should be the best-selling ones, not the first in the alphabet."
3. [DSA Q47](../08-dsa/interview.md#advanced): 100 million words
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

**Pattern:** sorting and binary search. The words with one prefix stand next to each other in a sorted list. A trie also works.

```python
from bisect import bisect_left


def suggested_products(products, search_word):
    products.sort()
    result, prefix, start = [], "", 0
    for ch in search_word:
        prefix += ch
        start = bisect_left(products, prefix, start)
        result.append([p for p in products[start:start + 3] if p.startswith(prefix)])
    return result
```

- **Cost:** O(n log n) comparisons for the sorting, then O(m log n) for the searches.
- **1. New products:** inserting into a sorted Python list moves O(n) entries. That is fine for thousands of products. For millions, use a trie or a sorted container. Or build a new list every few minutes in the background and swap it in, if a short delay is allowed.
- **2. Best-selling:** the alphabet no longer helps. Store the three best products at each trie node. A search is then O(m), but each changed sales number may touch all nodes on the word's path.
- **A passing answer** asks how fresh the suggestions must be, before it chooses.
- Lessons: [tries](../08-dsa/17_tries.ipynb), [binary search](../08-dsa/06_binary_search.ipynb)
</details>

### Set 5 — Coding, one hard problem (60 min)

**Goal:** get to a correct solution of a hard problem, with a plan that you explain before the code.

**Time plan:** 5 min understanding + 15 min plan + 20 min code + 8 min tests + 12 min follow-ups = **60 min**

<details><summary>Tasks: open when the clock runs</summary>

[778 · Swim in Rising Water](https://leetcode.com/problems/swim-in-rising-water/) (Hard)

If you have no idea after ten minutes, say what a slow solution would look like, and write that one. A slow, correct solution is worth much more than half of a fast one.
</details>

<details><summary>Follow-ups: open at minute 48</summary>

- "Solve it in a completely different way. Only the idea, no code."
- [DSA Q31](../08-dsa/interview.md#intermediate): which questions come before the algorithm?
- [DSA Q42](../08-dsa/interview.md#advanced): can you do better?
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

**Pattern:** Dijkstra with "the highest cell on the way" instead of a sum.

```python
import heapq


def swim_in_water(grid):
    n = len(grid)
    heap, seen = [(grid[0][0], 0, 0)], {(0, 0)}
    while heap:
        level, r, c = heapq.heappop(heap)          # the lowest level that reaches a new cell
        if r == c == n - 1:
            return level
        for nr, nc in ((r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)):
            if 0 <= nr < n and 0 <= nc < n and (nr, nc) not in seen:
                seen.add((nr, nc))
                heapq.heappush(heap, (max(level, grid[nr][nc]), nr, nc))
```

- **Cost:** O(n² log n) time and O(n²) memory for n × n cells.
- **Another way:** guess a water level and test with a simple search whether the end can be reached. Binary search finds the smallest level that works. Or add the cells from low to high and join neighbours with union–find, until start and end are connected.
- **A passing answer** says early: "The cost of a path is its highest cell, not the sum." A slow first solution, correctly tested, still earns a 2 for *approach* if you can say what makes it slow.
- Lessons: [shortest paths](../08-dsa/16_shortest_paths_and_mst.ipynb), [union–find](../08-dsa/15_topological_sort_and_union_find.ipynb)
</details>

## 5. SQL

Both sets use the small [shop database](../02-core-cs/01-databases/05_joins.ipynb) of the databases track. Prepare a notebook called `mock.private.ipynb` before the clock runs. Git ignores files with `.private.` in the name.

```python
from studykit.datasets import shop_db
from studykit.sql import run_sql, schema, tables

conn = shop_db()                                   # a fresh copy in memory, nothing can break
print(tables(conn))
run_sql(conn, "SELECT * FROM orders LIMIT 3")
```

For all tasks: **revenue** is `quantity * unit_price` from `order_items`. An order counts unless its status is `cancelled`.

### Set 6 — SQL screen (45 min)

**Goal:** three correct queries. Before each one, say what one row of the result stands for.

**Time plan:** 5 min look at the tables + 10 min task 1 + 12 min task 2 + 10 min task 3 + 8 min questions = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

1. For each city: how many customers live there, and how many of them have at least one order that counts? Cities without buyers must appear too.
2. Which products were bought by customers from **at least two different cities**? Show the product and the number of cities.
3. Marketing wants to ask for reviews. List customer and product for everything that was **delivered** to a customer who hasn't reviewed that product yet.
</details>

<details><summary>Follow-ups: open at minute 37</summary>

- [Databases Q5](../02-core-cs/01-databases/interview.md#1-relational-model-and-sql-basics): the order in which a query is evaluated
- [Databases Q17](../02-core-cs/01-databases/interview.md#2-joins-and-subqueries): `NOT IN` returns nothing
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

**Task 1.** Tokyo is the test. The condition on the status belongs in `ON`. In `WHERE`, it removes Tokyo, and London shrinks to one customer.

```sql
SELECT c.city,
       COUNT(DISTINCT c.customer_id) AS customers,
       COUNT(DISTINCT o.customer_id) AS buyers
FROM customers AS c
LEFT JOIN orders AS o
       ON o.customer_id = c.customer_id
      AND o.status <> 'cancelled'
GROUP BY c.city
ORDER BY buyers DESC, c.city;
```

```text
     city  customers  buyers
Bengaluru          2       2
   Berlin          1       1
   London          2       1
   Madrid          1       1
Singapore          1       1
    Tokyo          1       0
```

**Task 2.** Count *different* cities. With a plain `COUNT(c.city)`, the Coffee Maker appears too, although both buyers live in Bengaluru.

```sql
SELECT p.name, COUNT(DISTINCT c.city) AS cities
FROM order_items AS oi
JOIN orders    AS o ON o.order_id = oi.order_id
JOIN customers AS c ON c.customer_id = o.customer_id
JOIN products  AS p ON p.product_id = oi.product_id
WHERE o.status <> 'cancelled'
GROUP BY p.product_id, p.name
HAVING COUNT(DISTINCT c.city) >= 2
ORDER BY cities DESC, p.name;
```

```text
                                 name  cities
Designing Data-Intensive Applications       2
                            Gift Card       2
                          Pixel Phone       2
                  Python Crash Course       2
```

**Task 3.** Both columns must match in the subquery. If you compare only the product, Chen's missing review of the Python book disappears, because Asha has reviewed it.

```sql
SELECT DISTINCT c.name AS customer, p.name AS product
FROM orders AS o
JOIN order_items AS oi ON oi.order_id = o.order_id
JOIN customers   AS c  ON c.customer_id = o.customer_id
JOIN products    AS p  ON p.product_id = oi.product_id
WHERE o.status = 'delivered'
  AND NOT EXISTS (SELECT 1 FROM reviews AS r
                  WHERE r.customer_id = o.customer_id
                    AND r.product_id  = oi.product_id)
ORDER BY customer, product;
```

```text
   customer             product
   Asha Rao          Chef Knife
   Asha Rao           Gift Card
   Chen Wei Python Crash Course
Diego Lopez           Bookshelf
```

- **A passing answer:** all three results are right, or you found your own mistake by looking at a row that surprised you.
- Lessons: [joins](../02-core-cs/01-databases/05_joins.ipynb), [subqueries](../02-core-cs/01-databases/06_subqueries_and_ctes.ipynb), [SQL interview playbook](../02-core-cs/01-databases/17_sql_interview_playbook.ipynb)
</details>

### Set 7 — SQL for analysis, and questions about databases (60 min)

**Goal:** two queries with window functions, then explain what happens inside the database.

**Time plan:** 20 min task 1 + 15 min task 2 + 20 min questions + 5 min your questions = **60 min**

<details><summary>Tasks: open when the clock runs</summary>

1. Show the revenue for **every** month from March to October 2025, by order date. Add the average of this month and the two months before. A month without revenue counts as 0.
2. With which order did the shop pass a total revenue of 3,000? Show the order, its date, its value and the running total. Orders of the same day count in the order of their number.
</details>

<details><summary>Follow-ups: open at minute 35, 5 minutes each</summary>

- [Databases Q12](../02-core-cs/01-databases/interview.md#2-joins-and-subqueries): the revenue is too high
- [Databases Q41](../02-core-cs/01-databases/interview.md#5-indexes-and-performance): a slow query
- [Databases Q38](../02-core-cs/01-databases/interview.md#5-indexes-and-performance): an index on several columns
- [Databases Q46](../02-core-cs/01-databases/interview.md#6-transactions-and-concurrency): two people change the same data
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

**Task 1.** June has only a cancelled order, so it disappears when you group the orders. Build the list of months first, then join. Without that list, the average for July is 1057.3 instead of 551.7. It takes April, because May and April are then the two rows before.

```sql
WITH RECURSIVE months(month) AS (
    SELECT '2025-03'
    UNION ALL
    SELECT strftime('%Y-%m', month || '-01', '+1 month')
    FROM months WHERE month < '2025-10'
),
revenue AS (
    SELECT strftime('%Y-%m', o.order_date) AS month,
           SUM(oi.quantity * oi.unit_price) AS revenue
    FROM orders AS o
    JOIN order_items AS oi ON oi.order_id = o.order_id
    WHERE o.status <> 'cancelled'
    GROUP BY 1
)
SELECT m.month,
       COALESCE(r.revenue, 0) AS revenue,
       ROUND(AVG(COALESCE(r.revenue, 0)) OVER (
           ORDER BY m.month ROWS BETWEEN 2 PRECEDING AND CURRENT ROW), 1) AS avg_3m
FROM months AS m
LEFT JOIN revenue AS r ON r.month = m.month
ORDER BY m.month;
```

```text
  month  revenue  avg_3m
2025-03    738.0   738.0
2025-04   1517.0  1127.5
2025-05    129.0   794.7
2025-06      0.0   548.7
2025-07   1526.0   551.7
2025-08    129.0   551.7
2025-09    744.0   799.7
2025-10    100.0   324.3
```

March and April average over fewer than three months, because the list begins in March. Say that aloud.

**Task 2.** First one row per order, then the running total, then the first row that reaches the limit. You can't filter on a window function in the same `SELECT`, so it needs its own step.

```sql
WITH order_values AS (
    SELECT o.order_id, o.order_date,
           SUM(oi.quantity * oi.unit_price) AS value
    FROM orders AS o
    JOIN order_items AS oi ON oi.order_id = o.order_id
    WHERE o.status <> 'cancelled'
    GROUP BY o.order_id, o.order_date
),
running AS (
    SELECT order_id, order_date, value,
           SUM(value) OVER (ORDER BY order_date, order_id
                            ROWS UNBOUNDED PRECEDING) AS total
    FROM order_values
)
SELECT order_id, order_date, value, total
FROM running
WHERE total >= 3000
ORDER BY total
LIMIT 1;
```

```text
 order_id order_date  value  total
      106 2025-07-01  677.0 3061.0
```

- **A passing answer:** June appears with 0, and you mention what happens with two orders on one day.
- Lessons: [window functions](../02-core-cs/01-databases/07_window_functions.ipynb), [SQL for analytics](../02-core-cs/01-databases/16_sql_for_analytics_patterns.ipynb), [indexes](../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb)
</details>

## 6. Statistics, data work and machine learning

### Set 8 — Statistics and A/B testing (60 min)

**Goal:** explain statistics so that a product manager can use it, and don't trust a result too early.

**Time plan:** 15 min three questions + 20 min design a test + 15 min read a result + 10 min follow-ups = **60 min**

<details><summary>Tasks: open when the clock runs</summary>

**Minutes 0–15**, 5 minutes each: [Math Q10](../03-math/interview.md#3-probability-and-bayes-rule) (a positive test), [Math Q28](../03-math/interview.md#7-confidence-intervals) (a confidence interval), [Math Q32](../03-math/interview.md#8-hypothesis-testing) (a p-value for a product manager).

**Minutes 15–35:** [Math Q41](../03-math/interview.md#10-ab-testing) (a test for a new checkout). Include the sample size ([Math Q42](../03-math/interview.md#10-ab-testing)): 4 % of the users buy today, and a rise to 4.4 % would pay for the work.

**Minutes 35–50:** the test has run for its planned three weeks. Users were divided 50 : 50. Should the new checkout go live?

| Group | Users | Buyers | Conversion |
|---|---|---|---|
| A, old | 41,800 | 1,672 | 4.00 % |
| B, new | 40,600 | 1,786 | 4.40 % |

The analyst adds: "The difference is 0.40 percentage points, 95 % interval 0.13 to 0.67, p = 0.004."
</details>

<details><summary>Follow-ups: open at minute 50</summary>

- [Math Q43](../03-math/interview.md#10-ab-testing): looking at the result every day
- [Math Q35](../03-math/interview.md#8-hypothesis-testing): a tiny effect with millions of users
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **Sample size:** the rule of thumb is 16 × p(1 − p) / δ² = 16 × 0.04 × 0.96 / 0.004² = 38,400 users **per group**. The exact formula gives about 39,500. Both groups are large enough.
- **The result:** the analyst's numbers are correct, but **don't ship**. The groups differ by 1,200 users. With a fair 50 : 50 split, a difference of this size or more has a probability of about 0.00003 (chi-square test: 17.5). Something loses users in one group, perhaps a page that crashes before it is counted. Then A and B are no longer comparable. Find the cause, repair it, repeat the test. [Math Q44](../03-math/interview.md#10-ab-testing) explains it.
- **A passing answer** checks the group sizes before the p-value, or does so after one hint. It also says what the test can't show, such as returns after three months.
- Lessons: [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb), [hypothesis testing](../03-math/04-statistics/04_hypothesis_testing.ipynb)
</details>

### Set 9 — Working with data (45 min)

**Goal:** show that you ask before you calculate, and that you don't believe a perfect result.

**Time plan:** 10 min question 1 + 25 min four questions + 10 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

1. [Data science Q3](../04-data-science/interview.md#1-the-workflow-and-numpy-lessons-01-02): "Reduce churn!" (10 minutes: ask your questions aloud, and answer them with an assumption)
2. [Data science Q28](../04-data-science/interview.md#5-exploratory-analysis-and-visualization-lessons-09-11): a dataset you have never seen (7 minutes)
3. [Data science Q14](../04-data-science/interview.md#2-pandas-selection-groups-joins-and-time-lessons-03-06): joins that multiply rows (5 minutes)
4. [Data science Q22](../04-data-science/interview.md#4-data-cleaning-lesson-08): why values are missing (5 minutes)
5. [Data science Q40](../04-data-science/interview.md#7-leakage-and-splitting-lesson-14): 99 % AUC (8 minutes)
</details>

<details><summary>Follow-ups: open at minute 35</summary>

- "The sales team wants to call it churn after 30 days, not 90. What changes for you?"
- [Data science Q41](../04-data-science/interview.md#7-leakage-and-splitting-lesson-14): which split? Answer for the churn model.
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **30 days instead of 90:** the label changes, so the training data, the model and all old comparisons change too. You get more positive cases and get them earlier. But many of them would have come back anyway, and an offer to them costs money. Show both definitions on last year's data before anyone decides.
- **Split:** by time, because the model predicts the future. And all rows of one customer stay on one side, if the model is meant for new customers.
- **A passing answer** to question 1 names the decision that follows from the model ("who gets a call?") before any algorithm.
- Lessons: [workflow](../04-data-science/01_data_science_workflow.ipynb), [leakage and splitting](../04-data-science/14_data_leakage_and_splitting.ipynb)
</details>

### Set 10 — Machine learning theory (45 min)

**Goal:** explain the classics with a picture or a number, not with a definition.

**Time plan:** 36 min six questions + 9 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

6 minutes each. Draw something for at least two of them.

1. [ML Q6](../05-machine-learning/interview.md#1-foundations-foundations-lessons-01-04): bias and variance
2. [ML Q9](../05-machine-learning/interview.md#2-linear-models-and-regularisation-supervised-lessons-01-03): L1 and L2
3. [ML Q17](../05-machine-learning/interview.md#3-trees-ensembles-and-boosting-supervised-lessons-04-06): bagging and boosting
4. [ML Q24](../05-machine-learning/interview.md#4-support-vector-machines-and-naive-bayes-supervised-lessons-07-08): calibration
5. [ML Q35](../05-machine-learning/interview.md#6-evaluation-and-tuning-evaluation-and-tuning-lessons-01-06): ROC or PR
6. [ML Q36](../05-machine-learning/interview.md#6-evaluation-and-tuning-evaluation-and-tuning-lessons-01-06): cross-validation
</details>

<details><summary>Follow-ups: open at minute 36</summary>

- "Your random forest reaches 99 % accuracy on the training data. Is it overfitting?"
- "For which of the models that you mentioned do you scale the features?"
- [ML Q40](../05-machine-learning/interview.md#6-evaluation-and-tuning-evaluation-and-tuning-lessons-01-06): where do you set the threshold?
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **99 % on training data:** that alone says little. Deep trees nearly memorise their data, and averaging repairs much of it. Only the validation or out-of-bag score tells you. Compare *that* one with a simpler model.
- **Scaling:** yes for models with a penalty on the coefficients (L1, L2), and for models that use distances. No for trees, forests and boosted trees, because a split only needs the order of the values.
- **A passing answer** says when the choice matters. For example: "PR, because only 1 % of the cases are positive."
- Lessons: [bias and variance](../05-machine-learning/01-foundations/03_bias_variance_tradeoff.ipynb), [classification metrics](../05-machine-learning/04-evaluation-and-tuning/02_classification_metrics.ipynb), [gradient boosting](../05-machine-learning/02-supervised/06_gradient_boosting.ipynb)
</details>

## 7. Deep learning and Gen AI

### Set 11 — Deep learning (45 min)

**Goal:** connect formulas with what you see during training.

**Time plan:** 36 min six questions + 9 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

6 minutes each. Write the formula for question 5 on paper, with the shapes of the matrices.

1. [DL Q7](../06-deep-learning/interview.md#1-neural-network-foundations-lessons-01-04): backpropagation
2. [DL Q15](../06-deep-learning/interview.md#2-optimisation-and-training-dynamics-lessons-05-06): gradients that vanish or explode
3. [DL Q18](../06-deep-learning/interview.md#3-regularisation-and-normalisation-lesson-07): BatchNorm, LayerNorm, RMSNorm
4. [DL Q22](../06-deep-learning/interview.md#4-pytorch-in-practice-lessons-08-09): `eval()` and `no_grad()`
5. [DL Q37](../06-deep-learning/interview.md#7-attention-and-transformers-lessons-14-15): attention as a formula
6. [DL Q41](../06-deep-learning/interview.md#7-attention-and-transformers-lessons-14-15): the causal mask
</details>

<details><summary>Follow-ups: open at minute 36</summary>

- [DL Q52](../06-deep-learning/interview.md#9-practical-deep-learning-lesson-19): the loss doesn't go down
- [DL Q54](../06-deep-learning/interview.md#9-practical-deep-learning-lesson-19): how much memory?
- "You doubled the batch size, and after the same number of epochs the model is worse. Why?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **Double batch size:** the same number of epochs now has only half as many update steps. Raise the learning rate (often in proportion for SGD, more carefully for Adam), use a warm-up, and compare again after the same number of *steps*. [DL Q13](../06-deep-learning/interview.md#2-optimisation-and-training-dynamics-lessons-05-06) says more.
- **Shapes for question 5:** Q is (T, d), K is (S, d), so Q·Kᵀ is (T, S). The softmax runs over the S keys. With V as (S, d), the result is (T, d).
- **A passing answer** to "the loss doesn't go down" begins with one small batch that the network must be able to memorise. It doesn't begin with a new architecture.
- Lessons: [attention](../06-deep-learning/14_attention_mechanism.ipynb), [training dynamics](../06-deep-learning/06_training_dynamics.ipynb), [practical deep learning](../06-deep-learning/19_practical_deep_learning.ipynb)
</details>

### Set 12 — Generative AI (45 min)

**Goal:** explain how language models work and where they fail, with numbers.

**Time plan:** 36 min six questions + 9 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

6 minutes each:

1. [Gen AI Q2](../07-gen-ai/interview.md#1-llm-foundations-01-llm-foundations): tokens
2. [Gen AI Q7](../07-gen-ai/interview.md#1-llm-foundations-01-llm-foundations): choosing the next token
3. [Gen AI Q16](../07-gen-ai/interview.md#2-architectures-02-architectures): the size of a KV cache (calculate aloud)
4. [Gen AI Q23](../07-gen-ai/interview.md#3-training-and-alignment-03-training-and-alignment): LoRA
5. [Gen AI Q44](../07-gen-ai/interview.md#6-retrieval-augmented-generation-06-rag): RAG, fine-tuning or long context
6. [Gen AI Q50](../07-gen-ai/interview.md#6-retrieval-augmented-generation-06-rag): a RAG system gives a wrong answer
</details>

<details><summary>Follow-ups: open at minute 36</summary>

- "You want to switch to a better embedding model. What happens to your index?"
- "Your provider switches off your model in 60 days. What do you do?"
- [Gen AI Q43](../07-gen-ai/interview.md#5-prompting-and-evaluation-05-prompting-and-evaluation): made-up answers
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **New embedding model:** vectors of two models can't be compared. All documents must be embedded again. Build a second index next to the old one, compare recall@k on the same test questions, then switch.
- **Model switched off:** run your evaluation set on two candidates now, adapt the prompts, send a small part of the traffic to the new model, and keep the old one as a way back while it exists. If you have no evaluation set, that is the first task.
- **A passing answer** debugs question 6 from the front: was the text in the collection, was it found, was it in the prompt, did the model use it?
- Lessons: [why RAG](../07-gen-ai/06-rag/01_why_rag.ipynb), [RAG evaluation](../07-gen-ai/06-rag/07_rag_evaluation_and_failure_modes.ipynb), [LoRA](../07-gen-ai/03-training-and-alignment/03_peft_lora_qlora.ipynb)
</details>

### Set 13 — Designing LLM systems (60 min)

**Goal:** design around a model that is slow, expensive and sometimes wrong.

**Time plan:** 15 min task 1 + 35 min task 2 + 10 min follow-ups = **60 min**

<details><summary>Tasks: open when the clock runs</summary>

**1.** [System design Q50](../10-system-design/interview.md#advanced): a summary of the reviews on each product page (15 minutes)

**2.** Design an assistant for the **900 service technicians** of a company that builds lifts (35 minutes).

- They ask about faults, often inside a lift shaft with a bad connection. Each asks about 15 questions per working day of ten hours.
- Sources: 40,000 pages of manuals (a third of them scanned), 200,000 old repair reports, and a stock system for spare parts.
- A wrong answer about the brake can injure somebody.
</details>

<details><summary>Follow-ups: open at minute 50</summary>

- "The manual for model B7 was corrected yesterday. When does the assistant know?"
- [Gen AI Q41](../07-gen-ai/interview.md#5-prompting-and-evaluation-05-prompting-and-evaluation): how do you test it before the launch?
- [Gen AI Q37](../07-gen-ai/interview.md#4-inference-and-serving-04-inference-and-serving): the bill is too high
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **Load:** 900 × 15 = 13,500 questions per day. Over ten hours, that is about 0.4 per second, and perhaps 1.1 at peak. The load is **not** the problem. Correctness and the bad connection are.
- **Size:** about 80,000 pieces of manual (two per page) and 200,000 reports. 280,000 vectors with 1,024 numbers of 4 bytes need 1.1 GB. One ordinary server is enough.
- **Retrieval:** scanned pages need text recognition and a check. Model and version number are stored with each piece and used as a **filter**. Error codes need keyword search next to embeddings. Reports help with ideas, but the manual wins if they disagree.
- **Answers:** always with the page. For everything about safety, show the original page instead of a new wording. If nothing is found, say so and give the phone number of an expert.
- **Stock** is a function call to the stock system, not a document in the index.
- **Bad connection:** short answers, streaming, and the manuals of today's jobs saved on the device in the morning.
- **Corrected manual:** a change starts a new indexing job for this document. The old version is removed from the search at the same moment. Promise a time, for example 15 minutes, and measure it.
- **A passing answer** says within ten minutes what makes this system special. Compare with the [LLM platform](../10-system-design/02-case-studies/14_llm_application_platform.md).
</details>

## 8. System design

### Set 14 — System design (60 min)

**Goal:** a design that works from end to end by minute 30, with numbers that decide something.

**Time plan:** 10 min requirements and estimates + 10 min API and data + 10 min diagram + 20 min deep dives + 10 min follow-ups = **60 min**

<details><summary>Tasks: open when the clock runs</summary>

[DP-06 · Game leaderboard](../10-system-design/03-assignments/DP-06_game_leaderboard.md). Read only the prompt at the top. The rubric, the hints and the outline come later.

Solved it already? Take [DP-07 · Metrics and logging](../10-system-design/03-assignments/DP-07_metrics_and_logging_system.md) (hard) or [DP-01 · Pastebin](../10-system-design/03-assignments/DP-01_pastebin.md) (easier) with the same time plan.
</details>

<details><summary>Follow-ups: open at minute 50</summary>

- "Somebody has sent 10,000 invented match results in the last hour. What do you do now, and what do you change?"
- [System design Q22](../10-system-design/interview.md#intermediate): what breaks first at ten times the load? Answer for *your* design.
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **Reference:** open the rubric and the outline below the prompt, and tick what you had.
- **Invented results:** mark the player, take them off the visible board, and keep the raw events, so that you can calculate the board again without them. Later: results come from the game server and not from the phone, with a limit per player and a check for impossible values. Prizes are paid only after a review.
- **A passing answer** leaves nothing half-drawn: one result travels from the match to the board, and one player reads their rank.
- More rounds: the [mock plan of the system design bank](../10-system-design/interview.md#mock-interview-plan) has six problems, each with an interruption.
</details>

### Set 15 — Designing an ML system (60 min)

**Goal:** get from a business goal to a model in production, and spend no more than ten minutes on the model itself.

**Time plan:** 10 min goal and metrics + 10 min data and labels + 10 min features and model + 10 min decision and serving + 20 min follow-ups = **60 min**

<details><summary>Tasks: open when the clock runs</summary>

[ML Q58](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06): design a fraud detection system for card payments. Assume 200 payments per second at peak, and that 1 in 1,000 is fraud.
</details>

<details><summary>Follow-ups: open at minute 40, 5 minutes each</summary>

- [ML Q57](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06): training and live data differ
- [ML Q55](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06): a new version goes live
- [ML Q54](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06): the world changes
- "In December, twice as many honest customers complain about declined payments. The model's precision hasn't changed. How is that possible?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **December:** precision is a share, complaints are a number. With twice as many payments, the same share of wrong declines is twice as many people. Also look at groups: people who buy presents in new shops may be hit harder, while the average stays the same. So report wrong declines per 1,000 honest customers, and per group.
- **A passing answer** says when the labels arrive (weeks later), what happens to declined payments (no label at all), and what the system does if the model doesn't answer in time.
- Compare with [ML system design, case 1](../05-machine-learning/05-practice/05_ml_system_design.ipynb). As a second round, take the [recommendation system](../10-system-design/02-case-studies/13_ml_system_recommendations.md).
</details>

## 9. People rounds

### Set 16 — Behavioural (45 min)

**Goal:** four true stories, each about three minutes long, with a result.

**Time plan:** 5 min introduction + 32 min four stories + 8 min your questions = **45 min**

Prepare your stories with the [behavioural guide](03_behavioral_star.md) first. Don't read the prompts below before the round.

<details><summary>Tasks: open when the clock runs</summary>

8 minutes per story: 3 to tell it, 5 for the follow-ups. "Tell me about a time when …"

1. … your analysis showed something that the team didn't want to hear.
2. … you made a mistake in data, code or a model. How did you notice it?
3. … you had to decide although important information was missing.
4. … you and a colleague disagreed about a technical choice.
</details>

<details><summary>Follow-ups: ask all three after each story</summary>

- "What exactly did *you* do, and what did others do?"
- "How do you know that it helped?"
- "What would you do differently today?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

There is no solution to copy, only a check. A passing story

- explains the situation in at most 30 seconds, without internal names;
- says "I" for your own steps and "we" for the team's;
- ends with a result: a number, or an honest "it didn't work, because …";
- names something you do differently since then;
- is true. Follow-ups quickly find an invented story.

For the row *correctness*, ask: did the story answer the question that was asked? If you used the same story twice, you need more of them.
</details>

### Set 17 — The hiring manager: your project and five situations (45 min)

**Goal:** talk about your work so that somebody wants to work with you.

**Time plan:** 15 min your project + 25 min five situations + 5 min your questions = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

**Minutes 0–15:** present one project: 5 minutes to tell it, 10 minutes for the follow-ups. If you don't know how to structure it, [Data science Q49](../04-data-science/interview.md#9-putting-it-together-lesson-16) and [ML Q60](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06) show an order.

**Minutes 15–40**, 5 minutes each:

1. [Software engineering Q20](../02-core-cs/04-software-engineering/interview.md#5-project-management-essentials): two weeks late
2. [Software engineering Q24](../02-core-cs/04-software-engineering/interview.md#6-data-science-project-lifecycle): a good model without effect
3. [Software engineering Q26](../02-core-cs/04-software-engineering/interview.md#6-data-science-project-lifecycle): "When will the model be ready?"
4. [Software engineering Q40](../02-core-cs/04-software-engineering/interview.md#9-cicd-and-devops): production is broken
5. [Software engineering Q44](../02-core-cs/04-software-engineering/interview.md#10-clean-code-and-design-principles): 600 lines in one function
</details>

<details><summary>Follow-ups: the first two after your project, the last one after situation 1</summary>

- "Which decision in this project was wrong?"
- "What did it cost, and what did it bring?"
- "I don't like any of your three options. And now?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **A wrong decision:** name a real one, and how you noticed it. "None" isn't believable.
- **None of the options:** ask what matters most to the other person: the date, the scope or the quality. Then change the option that comes closest. Don't promise the impossible to end the talk.
- **A passing answer** starts with facts ("first I'd find out where exactly we are late"), gives options with a price, and ends with a next step.
- Lessons: [project management](../02-core-cs/04-software-engineering/05_project_management_essentials.md), [data science projects](../02-core-cs/04-software-engineering/06_data_science_project_lifecycle.md)
</details>

## 10. Three options

### Set 18 — Rust (45 min)

**Goal:** solve a small problem in Rust, and explain what the compiler wants from you. Take this set only if Rust is in the job ad or in your CV.

**Time plan:** 15 min problem + 25 min five questions + 5 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

1. [1046 · Last Stone Weight](https://leetcode.com/problems/last-stone-weight/) (Easy), in Rust (15 minutes)
2. [Rust Q2](../09-rust/interview.md#ownership), [Rust Q7](../09-rust/interview.md#borrowing), [Rust Q9](../09-rust/interview.md#borrowing), [Rust Q17](../09-rust/interview.md#traits-and-generics), [Rust Q24](../09-rust/interview.md#send-and-sync) (5 minutes each). The first one asks whether the code compiles. Decide first, then explain.
</details>

<details><summary>Follow-ups: open at minute 40</summary>

- "Your function takes a `Vec<i32>`. Why not `&[i32]`?"
- "What does it return for an empty list?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

**Pattern:** a max-heap that you always take the two largest values from.

```rust
use std::collections::BinaryHeap;

pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
    let mut heap = BinaryHeap::from(stones);
    while heap.len() > 1 {
        let (a, b) = (heap.pop().unwrap(), heap.pop().unwrap());
        if a > b {
            heap.push(a - b);
        }
    }
    heap.pop().unwrap_or(0)
}
```

- **`Vec` or slice:** the function turns the list into a heap without copying it, so it takes ownership. If the caller still needs the list, take `&[i32]` and copy inside. The signature shows that honestly.
- **Empty list:** `pop()` returns `None`, so the result is 0, without a crash.
- **A passing answer** says for each `unwrap()` why it can't fail here: the loop runs only with two or more stones.
- Lessons: [ownership](../09-rust/01-basics/06_ownership.md), [references and borrowing](../09-rust/01-basics/07_references_and_borrowing.md)
</details>

### Set 19 — Security (45 min)

**Goal:** find the hole, name the measure, and say what the measure does *not* cover. It is useful for AI/LLM roles, and for every job with customer data.

**Time plan:** 20 min four questions + 15 min scenario + 10 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

5 minutes each:

1. [Security Q5](../12-cybersecurity/interview.md#foundations): open doors on a server
2. [Security Q13](../12-cybersecurity/interview.md#web-application-security): three similar names
3. [Security Q15](../12-cybersecurity/interview.md#web-application-security): "we use parameters"
4. [Security Q42](../12-cybersecurity/interview.md#ai-security): an assistant that pays money back

Then the scenario, 15 minutes: [Security Q46](../12-cybersecurity/interview.md#scenarios), 40 GB in the night.
</details>

<details><summary>Follow-ups: open at minute 35</summary>

- [Security Q45](../12-cybersecurity/interview.md#scenarios): a key in the repository
- "In the scenario, your manager wants to switch the server off at once. What do you say?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

- **Switching off:** say yes to the goal and no to the way. Taking it off the network stops the loss just as fast, and the traces in memory stay. If disconnecting isn't possible, switching off is better than watching.
- **A passing answer** gives an order (stop, tell, save, search) and names one gap without being asked.
- The [practice plan of the security bank](../12-cybersecurity/interview.md#practice-plan) has four more rounds.
</details>

### Set 20 — Go (45 min)

**Goal:** solve a small problem in Go, and find bugs in code that you see for the first time. Take this set only if Go is in the job ad or in your CV.

**Time plan:** 15 min problem + 25 min five questions + 5 min follow-ups = **45 min**

<details><summary>Tasks: open when the clock runs</summary>

1. [933 · Number of Recent Calls](https://leetcode.com/problems/number-of-recent-calls/) (Easy), in Go (15 minutes)
2. [Go Q2](../13-go/interview.md#values-slices-maps-and-strings), [Go Q10](../13-go/interview.md#interfaces-and-errors), [Go Q22](../13-go/interview.md#goroutines-channels-and-context), [Go Q28](../13-go/interview.md#goroutines-channels-and-context), [Go Q36](../13-go/interview.md#services) (5 minutes each). All five show code that is wrong. Name the bug first, then explain it, then repair it.
</details>

<details><summary>Follow-ups: open at minute 40</summary>

- "You cut the slice at the front. What happens to the memory there?"
- "Why does `Ping` need a pointer receiver?"
</details>

<details><summary>Solutions and a passing answer: open after scoring</summary>

**Pattern:** a queue. New calls come in at the back, and old ones leave at the front.

```go
// RecentCounter keeps the times of the calls from the last 3000 ms, the oldest first.
type RecentCounter struct {
	calls []int
}

func Constructor() RecentCounter { return RecentCounter{} }

// Ping adds a call at time t and returns how many calls lie in [t-3000, t].
func (r *RecentCounter) Ping(t int) int {
	r.calls = append(r.calls, t)
	for r.calls[0] < t-3000 {
		r.calls = r.calls[1:]
	}
	return len(r.calls)
}
```

- **The memory in front:** after `r.calls[1:]`, nobody can reach the first place any more, but it still belongs to the array. It is freed when `append` finds no room and moves the rest to a new array. So the memory doesn't grow without end. In a test with 5 million calls, one per millisecond, the capacity never went above 4,095.
- **Pointer receiver:** `append` changes the header of the slice. With a value receiver, `Ping` would change a copy, and every call would return 1.
- **A passing answer** says why the loop can't run past the end: the new call is always inside the window. It also names the cost. A single `Ping` can remove many calls, but each call is added once and removed once. So the average is O(1).
- Lessons: [slices](../13-go/01-basics/04_arrays_slices_and_maps.md), [stacks, queues and deques](../13-go/05-data-structures/06_stacks_queues_and_deques.md)
</details>

## 11. Three full loops

Many companies spread their process over weeks: a talk with a recruiter, one or two technical screens, then several interviews in one day. A loop trains what single rounds can't: the fourth hour.

**Rules for the loop**

- Use only sets that you have **never opened**.
- Each break begins with 5 minutes for the first three scores. The rest is for water and a walk.
- Leave all solutions closed until the review on Sunday. A bad round mustn't spoil the next one, just as in real life.

**Day 1, a weekday evening, for all three roles** (95 minutes)

| Time | What | Minutes |
|---|---|---|
| 19:00–19:30 | Set 1: phone screen | 30 |
| 19:30–19:45 | break | 15 |
| 19:45–20:30 | Set 3: two medium problems | 45 |
| 20:30–20:35 | scores | 5 |

**Day 2, Saturday** (minutes in brackets)

| | Data Scientist | ML Engineer | AI/LLM Engineer |
|---|---|---|---|
| 1st round | 9:30–10:30 · [Set 7](#set-7--sql-for-analysis-and-questions-about-databases-60-min) (60) | 9:30–10:30 · [Set 5](#set-5--coding-one-hard-problem-60-min) (60) | 9:30–10:15 · [Set 4](#set-4--coding-one-problem-that-grows-45-min) (45) |
| break | 10:30–10:45 (15) | 10:30–10:45 (15) | 10:15–10:30 (15) |
| 2nd round | 10:45–11:45 · [Set 8](#set-8--statistics-and-ab-testing-60-min) (60) | 10:45–11:30 · [Set 10](#set-10--machine-learning-theory-45-min) (45) | 10:30–11:15 · [Set 12](#set-12--generative-ai-45-min) (45) |
| lunch | 11:45–12:30 (45) | 11:30–12:15 (45) | 11:15–12:00 (45) |
| 3rd round | 12:30–13:15 · [Set 10](#set-10--machine-learning-theory-45-min) (45) | 12:15–13:15 · [Set 15](#set-15--designing-an-ml-system-60-min) (60) | 12:00–13:00 · [Set 13](#set-13--designing-llm-systems-60-min) (60) |
| break | 13:15–13:30 (15) | 13:15–13:30 (15) | 13:00–13:15 (15) |
| 4th round | 13:30–14:15 · [Set 16](#set-16--behavioural-45-min) (45) | 13:30–14:15 · [Set 16](#set-16--behavioural-45-min) (45) | 13:15–14:00 · [Set 16](#set-16--behavioural-45-min) (45) |
| scores | 14:15–14:20 (5) | 14:15–14:20 (5) | 14:00–14:05 (5) |
| **Sum** | 290 min | 290 min | 275 min |

**Day 3, Sunday** (90 minutes): open the solutions of all six rounds, 15 minutes each. Give the score for *correctness*, write the mistakes log, and choose the two rounds that you repeat.

| | Data Scientist | ML Engineer | AI/LLM Engineer |
|---|---|---|---|
| Pure interview time | 4 h 45 min | 4 h 45 min | 4 h 30 min |
| Day 1 + 2 + 3 | 95 + 290 + 90 min | 95 + 290 + 90 min | 95 + 275 + 90 min |
| **Total time** | **7 h 55 min** | **7 h 55 min** | **7 h 40 min** |

Does your invitation mention a case? Then replace the third round of Saturday by one from [ML case interviews](04_ml_case_interviews.md). For a home assignment, see [take-home assignments](05_take_home_assignments.md).

## 12. Which set in which week

One step is one round plus 5 minutes for scores and about 30 minutes for solutions and the log. Plan 90 minutes per step.

Do you follow a plan from the [roadmaps](01_roadmaps.md)? Then a step isn't extra work. The first set of a week takes the place of the question bank and the spoken task. A second set in the same week takes the place of the lesson with ✂. The roadmaps have room for the full loop in their [last week](01_roadmaps.md#f--the-last-week). In the 8- and 12-week plans, the table below puts it earlier, so that you have time for repairs. Then plan about 8 extra hours for that week, or move its lessons back by a few days.

| Step | 4 weeks | 8 weeks | 12 weeks | Data Scientist | ML Engineer | AI/LLM Engineer |
|---|---|---|---|---|---|---|
| 1 | week 1 | week 1 | week 2 | [Set 2](#set-2--coding-warm-up-45-min) | [Set 2](#set-2--coding-warm-up-45-min) | [Set 2](#set-2--coding-warm-up-45-min) |
| 2 | week 1 | week 2 | week 3 | [Set 6](#set-6--sql-screen-45-min) | [Set 4](#set-4--coding-one-problem-that-grows-45-min) | [Set 11](#set-11--deep-learning-45-min) |
| 3 | week 2 | week 3 | week 4 | [Set 9](#set-9--working-with-data-45-min) | [Set 9](#set-9--working-with-data-45-min) | [Set 10](#set-10--machine-learning-theory-45-min) |
| 4 | week 2 | week 4 | week 5 | [Set 17](#set-17--the-hiring-manager-your-project-and-five-situations-45-min) | [Set 14](#set-14--system-design-60-min) | [Set 14](#set-14--system-design-60-min) |
| 5 | week 3 | week 5 | week 6 | [Set 4](#set-4--coding-one-problem-that-grows-45-min) | [Set 11](#set-11--deep-learning-45-min) | [Set 19](#set-19--security-45-min) |
| 6 | week 3 | week 6 | week 7 | [Set 12](#set-12--generative-ai-45-min) | [Set 17](#set-17--the-hiring-manager-your-project-and-five-situations-45-min) | [Set 17](#set-17--the-hiring-manager-your-project-and-five-situations-45-min) |
| 7 | – | – | week 8 | [Set 15](#set-15--designing-an-ml-system-60-min) | [Set 6](#set-6--sql-screen-45-min) | [Set 9](#set-9--working-with-data-45-min) |
| 8 | – | – | week 9 | [Set 11](#set-11--deep-learning-45-min) | [Set 12](#set-12--generative-ai-45-min) | [Set 6](#set-6--sql-screen-45-min) |
| full loop | week 4 | week 7 | week 10 | days 1–3 | days 1–3 | days 1–3 |
| repeat the two weakest rounds | – | week 8 | week 11 | | | |
| **Hours** | 9 + 8 = **17** | 9 + 8 + 3 = **20** | 12 + 8 + 3 = **23** | | | |

- **4 weeks:** two rounds per week, so about 3 hours. This only works if you know most topics already. Keep three or four days between the loop and the interview.
- **8 weeks:** one round per week, from the first week on. Don't wait until you feel ready.
- **12 weeks:** the first week is for the lessons. Week 12 stays empty of new things: sleep, your stories, your questions for the team.
- Is Rust, security or Go in the job ad? Then replace one step by set 18, 19 or 20.
- Used all sets? Go on with the [LeetCode list](../08-dsa/problems.md), the [design rounds](../10-system-design/interview.md#mock-interview-plan), and the [cross-topic questions](interview.md#cross-topic-questions).

## Visualize it

What do you do after a round? This diagram is the second table of section 2 as a picture:

```mermaid
flowchart TD
    A["All four rows<br/>are filled in"] --> B{"Any 0, or two rows<br/>with 1?"}
    B -->|"yes"| C["Back to the lessons,<br/>two or three hours"]
    B -->|"no"| D{"One row<br/>with 1?"}
    D -->|"yes"| E["One hour on<br/>exactly this row"]
    D -->|"no"| F["Passed: take<br/>the next set"]
    C --> G["Repeat the same round<br/>after a week"]
    E --> G
    G --> A
```

*Reading the diagram:* only one path leads out, and it needs a 2 in every row. A 3 in one row doesn't repair a 1 in another. Interviewers remember the hole.

## Common mistakes

- **Waiting until you feel ready.** That feeling doesn't come. The first round shows you *what* to learn, so do it in the first week or two.
- **Stopping the clock "only this once".** Then you train the version of the interview that doesn't exist.
- **Thinking silently when alone.** Speaking to a wall feels silly. But then you repeat the silence in the interview.
- **Scoring from memory in the evening.** By then you have read the solution, and your answer has become better in your head.
- **Opening the loop sets early.** They work only once. Keep them closed.
- **Doing round after round without repairs.** Ten rounds with the same mistake train the mistake.
- **Practising only your favourite round.** Look at your scores: the round that you avoid is usually the one that decides.

## Exercises

### Exercise 1 — your first round (easy)

Do set 1 today, alone, with a recording. Fill in the four rows, each with half a sentence that explains the number.

<details><summary>Solution</summary>

An example by Robin, an invented learner:

| Row | Score | Why |
|---|---|---|
| Understanding | 2 | asked which Python version for the question about the GIL |
| Approach | 2 | answer first, then a reason, in six of eight questions |
| Correctness | 1 | explained 502 and 504 the wrong way round, and didn't notice |
| Communication | 2 | one silence of 25 seconds at the dict question |

Result: one row with 1. So Robin works one hour on HTTP and repeats the round in a week. If all your numbers are 3, listen to the recording again.
</details>

### Exercise 2 — from score to plan (medium)

Robin's next two rounds, in the order understanding / approach / correctness / communication:

- Set 6: 2 / 2 / 1 / 3. Tokyo was missing in task 1.
- Set 2: 1 / 2 / 2 / 1. Robin began to type at once and said nothing for six minutes.

Write the line for the mistakes log for each round, and plan Robin's next week with at most three hours.

<details><summary>Solution</summary>

| What went wrong | What I do differently | Repeat on |
|---|---|---|
| a condition on the right table stood in `WHERE`, so rows without a partner disappeared | after each `LEFT JOIN`, count the rows of the left table and compare | tomorrow, in a week, in a month |
| typed before I had repeated the task, then silence | no typing before one example is written down; one spoken sentence per line of code | tomorrow, in a week, in a month |

The week: set 2 has two rows with 1, so it comes first.

- 1 hour: the first five minutes of six easy problems, aloud, without code.
- 1 hour: section 5 of the [joins lesson](../02-core-cs/01-databases/05_joins.ipynb) (`ON` and `WHERE`) and one of its exercises.
- 45 minutes: set 2 again, with a recording.

Set 6 follows in the week after. That is 2 hours and 45 minutes.
</details>

### Exercise 3 — build your own round (medium)

Take a real job ad. Mark three topics in it. Build a round of 45 minutes with six questions from at least three banks. Use no question that is already in a set.

<details><summary>Solution</summary>

An example for an invented company that rents out bicycles. The ad says "demand forecasts, experiments, clear reports":

1. [ML Q46](../05-machine-learning/interview.md#7-pipelines-time-series-and-recommenders-practice-lessons-01-03): how do you test a forecast?
2. [ML Q33](../05-machine-learning/interview.md#6-evaluation-and-tuning-evaluation-and-tuning-lessons-01-06): which error measure?
3. [Data science Q16](../04-data-science/interview.md#2-pandas-selection-groups-joins-and-time-lessons-03-06): `resample` and `rolling`
4. [Databases Q22](../02-core-cs/01-databases/interview.md#3-window-functions-and-analytics): a running total
5. [Math Q45](../03-math/interview.md#10-ab-testing): only new, or really better?
6. [Data science Q31](../04-data-science/interview.md#5-exploratory-analysis-and-visualization-lessons-09-11): charts that mislead

Time plan: 36 min six questions + 9 min follow-ups = 45 min. Good follow-ups turn a general question into *their* question: "What does rain do to your forecast?"
</details>

### Exercise 4 — the full loop (hard)

Do the loop of your role. On Sunday, decide: apply now, or repeat first? Write down the reason in two sentences.

<details><summary>Solution</summary>

A simple rule: **apply** if at least four of the six rounds are passed and no round has a 0. A real process takes weeks, so you have time to repair two rounds. **Repeat first** if a round failed that comes early in your process, often the phone screen and coding.

An example: "Five rounds passed, set 7 has a 1 for correctness, because I forgot the month without revenue. I apply on Monday, repeat window functions on Tuesday and set 7 on Saturday."
</details>

## Recap

- A mock round trains what reading can't: thinking, speaking and a clock, all at once.
- The clock doesn't stop, and the score comes before the solutions.
- One sheet for all rounds: understanding, approach, correctness, communication. A round is passed with 2 or more in each row.
- The lowest row is next week's hour. One line with the cause goes into the mistakes log.
- Keep the sets of your loop closed until you do the loop.
- For most roles: six training rounds, one loop, then repairs.

## Go deeper

- [Tech Interview Handbook: how candidates are evaluated in coding interviews](https://www.techinterviewhandbook.org/coding-interview-rubrics/) — a more detailed scoring sheet for coding rounds.
- [Tech Interview Handbook: mock interviews](https://www.techinterviewhandbook.org/mock-interviews/) — places where you can practise with other people.
- [Introduction to Machine Learning Interviews (Chip Huyen)](https://huyenchip.com/ml-interviews-book/) — a free book about roles, processes and questions.
- [DataLemur questions](https://datalemur.com/questions) — more SQL tasks that run in the browser.
- [The Critical Importance of Retrieval for Learning (Karpicke and Roediger, 2008)](https://learninglab.psych.purdue.edu/downloads/2008/2008_Karpicke_Roediger_Science.pdf) — the study behind "answer it, don't read it again".
- [How to practise DSA](../08-dsa/00_how_to_practice.md) — the method for coding problems, step by step.

**Next:** [lesson 07 — Progress tracker](07_progress_tracker_template.md).
