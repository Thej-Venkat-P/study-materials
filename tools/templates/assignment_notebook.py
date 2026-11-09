# %% [markdown]
# # {{TITLE}}
#
# **{{TRACK}}** · ~{{MINUTES}} min · Prerequisites: {{PREREQ}} · updated: {{DATE}}
#
# ## How this works
# - Each task has a question, a cell where you write your answer, and a check that prints ✓ or ✗.
# - The checks never stop "Run All", so you can work through tasks in any order.
# - Solutions are hidden under each task — try first, then compare.

# %%
# Setup
from studykit.sql import connect, run_sql, check_query

conn = connect("../data/shop.db", read_only=True)

# %% [markdown]
# ### Task 1 — … (easy)
# Question text. Expected columns: `a`, `b`.

# %%
query = """
-- your SQL here
"""
check_query(conn, query, expected_task_1, name="Task 1")  # noqa: F821  (expected_* defined in setup when real)

# %% [markdown]
# <details><summary>Solution</summary>
#
# ```sql
# SELECT …
# ```
# Why: …
# </details>
#
# ### Task 2 — …
#
# (repeat for at least 5 tasks, easy → hard)
#
# ## More practice
# - [External practice set](https://example.com) — what's there
# - [Another](https://example.com) — …
