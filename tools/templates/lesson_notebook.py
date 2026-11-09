# %% [markdown]
# # {{TITLE}}
#
# **{{TRACK}}** · ~{{MINUTES}} min · Level: {{LEVEL}} · Prerequisites: {{PREREQ}} · updated: {{DATE}}
#
# ## What you'll learn
# - outcome 1 (a verb you can check: "explain…", "write…", "spot…")
# - outcome 2
# - outcome 3
#
# ## Big picture
# Plain-English intuition first, with an everyday analogy, then why this matters
# (where it shows up in real code, data work and interviews).

# %%
# Setup: shared plot style, teaching diagrams and exercise checks
from studykit import style, viz
from studykit.exercises import check, check_value

style.use()

# %% [markdown]
# ## 1. First concept
# Explain the idea in a few short paragraphs before showing any code.
# Define every new term the first time it appears.
#
# **Example:**

# %%
# A small, focused example with comments where they help
print("hello")

# %% [markdown]
# **What just happened:** walk through the output line by line.
#
# ## 2. Second concept
# …

# %%
# example 2

# %% [markdown]
# ## Visualize it
# Say what the picture shows and what to look for in it.

# %%
import matplotlib.pyplot as plt

fig, ax = plt.subplots()
ax.plot([0, 1, 2], [0, 1, 4], marker="o")
ax.set_title("Replace with a plot that teaches")
plt.show()

# %% [markdown]
# ## Common mistakes
# - mistake → why it happens → how to avoid it
#
# ## Interview corner
# **Q: a question an interviewer might ask?**
#
# <details><summary>Answer</summary>
#
# A short model answer.
# </details>
#
# ## Exercises
# Try each one before opening the solution. The check cell prints ✓ or ✗ and never stops "Run All".
#
# ### Exercise 1 — warm-up (easy)
# Task description.

# %%
def exercise_1(x):
    raise NotImplementedError  # ← your code here


check(exercise_1, [(1, 1), (2, 4)])

# %% [markdown]
# <details><summary>Solution</summary>
#
# ```python
# def exercise_1(x):
#     return x * x
# ```
# Why it works: …
# </details>
#
# ### Exercise 2 — apply it (medium)
# …

# %%
def exercise_2(x):
    raise NotImplementedError  # ← your code here


check(exercise_2, [(1, 2)])

# %% [markdown]
# <details><summary>Solution</summary>
#
# ```python
# def exercise_2(x):
#     return 2 * x
# ```
# </details>
#
# ### Exercise 3 — stretch (hard)
# …

# %%
def exercise_3(x):
    raise NotImplementedError  # ← your code here


check(exercise_3, [(1, 3)])

# %% [markdown]
# <details><summary>Solution</summary>
#
# ```python
# def exercise_3(x):
#     return 3 * x
# ```
# </details>
#
# ## Recap
# - key point 1
# - key point 2
# - key point 3
#
# ## Go deeper
# - [Official docs page](https://docs.python.org/3/) — what you'll find there and why it's worth it
# - [A course or book chapter](https://example.com) — …
# - [An interactive or visual resource](https://example.com) — …
#
# **Next:** [next lesson](next_lesson.ipynb)
