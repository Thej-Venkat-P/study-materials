# LD-03 · Text editor with undo

**Combines:** low-level design [01 — class diagrams](../04-low-level-design/01_method_and_class_diagrams.ipynb), [02 — patterns](../04-low-level-design/02_patterns_in_interviews.ipynb) (section 6, command) and [07 — chess](../04-low-level-design/07_chess.ipynb) (a move as a list of edits) · ~60 min · Level: Core · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design the core of a text editor. There is no screen and no keyboard, only the classes behind them.

- The editor holds one text and a **cursor**. Letters are typed at the cursor, and backspace removes the letter before it.
- A part of the text can be **selected**. Typing, pasting and backspace then replace or remove this part. Copy, cut and paste work as you know them.
- **Replace all** exchanges every occurrence of a word.
- **Undo** takes back the last step, **redo** repeats it. Both work many times in a row. Words that were typed come back as *whole words*, not letter by letter.
- The history keeps the last 1,000 steps.

Out of scope for now: fonts and colours, files, several people in one text.

**Deliver** (the minutes are a suggestion):
- questions and a short list of requirements (5 min);
- a table of classes with their jobs, and a class diagram (10 min);
- code for typing, selecting, cut and paste, undo and redo (30 min);
- 5 to 7 tests, one of them with random actions (10 min);
- answers to two changes: *"the file has 1 GB"* and *"show a star if something isn't saved"* (5 min).

## Rubric

Score yourself with the points table in section 1 of [lesson 01](../04-low-level-design/01_method_and_class_diagrams.ipynb). This list shows what to look for in this task.

**Basics**

- [ ] Undo and redo work with two stacks.
- [ ] A new change after an undo clears the redo stack.
- [ ] A step stores the **removed text**, so that undo can bring it back.
- [ ] Undo with an empty history does nothing and doesn't crash.

**Solid**

- [ ] The text is changed in only **one** place of the code.
- [ ] The history and the text are separate classes or at least separate parts.
- [ ] Letters are joined to words, and moving the cursor ends the word.
- [ ] Replace all is one step, however many places it changes.
- [ ] Undo also restores the cursor and the selection.

**Strong**

- [ ] One description fits **all** changes, so undo has no branch for each kind of action.
- [ ] Actions that change nothing (backspace at the very beginning, cut without a selection) don't get into the history.
- [ ] A random test takes everything back and compares with the start.
- [ ] Knows the price of a plain string and names a better structure for large files.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Write down three actions: type "x" at place 5, remove the three letters at place 5, paste "hello" over two selected letters. What do you have to remember to take back each of them? Compare the three notes.
</details>

<details><summary>Hint 2 — one form for everything</summary>

All three say: "At place p, the text A was replaced by the text B." For typing, A is empty. For removing, B is empty. What does the opposite of such a note look like?
</details>

<details><summary>Hint 3 — when does a word end?</summary>

Undo should take back "hello", not "o". So typed letters join the step before. But when may they **not** join? Collect the cases: after a space, after … There are at least four. Perhaps one boolean is enough for all of them.
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Questions and answers**

| Question | Answer here | What it decides |
|---|---|---|
| What is one step when I type? | a word, with the space before it | typed letters join the last step |
| Is moving the cursor a step? | no, but it ends the word | the history stores only changes of the text |
| After an undo, what is selected? | the same as before the step | a step stores the selection before and after |
| Does copy count as a step? | no, and undo doesn't change the clipboard | the clipboard lives outside the history |
| How large is the text? | some pages; large files later | a plain string is enough, behind one method |

**2. Objects**

| Word in the task | Becomes | Job in one sentence |
|---|---|---|
| editor | class `Editor` | turns actions into steps, holds text, selection and clipboard |
| change | dataclass `Edit` | at place `at`, `removed` was replaced by `inserted` |
| what one undo takes back | dataclass `Step` | some edits, and the selection before and after |
| history | class `History` | two stacks, the limit, and the question "does this join the last step?" |
| cursor | nothing | a selection whose start and end are equal |
| typing, cutting, pasting | methods, no classes | all of them create the same kind of `Step` |

The two deletions in this table make the design small. The **cursor** needs no class of its own, because an empty selection does the same job. And we don't need one **command class** per action, because one form describes them all:

| Action | `at` | `removed` | `inserted` |
|---|---|---|---|
| type "x" at place 5 | 5 | | x |
| backspace after place 5 | 4 | the letter there | |
| paste "new" over "old" at place 8 | 8 | old | new |
| undo of the line above | 8 | new | old |

The last line shows the trick: **the opposite of an edit is an edit**, with the two texts exchanged. So undo needs no code of its own for each action.

```mermaid
classDiagram
    class Editor {
        +text: str
        +selection: start, end
        -clipboard: str
        +type(letter)
        +select(start, end)
        +cut() copy() paste()
        +replace_all(old, new) count
        +undo() redo()
        -apply(edit)
    }
    class History {
        -done: stack of Step
        -undone: stack of Step
        -open: bool
        +add(step)
        +undo() Step
        +redo() Step
        +close()
    }
    class Step {
        edits: list of Edit
        before, after: selection
    }
    class Edit {
        at: int
        removed, inserted: str
        +reversed() Edit
    }
    Editor "1" *-- "1" History
    History "1" o-- "many" Step
    Step "1" *-- "1..*" Edit
```

**3. The two stacks**

```mermaid
flowchart LR
    N["new change"] -->|"1. add"| D["done<br/>top: last step"]
    N -.->|"2. clear"| U["undone<br/>top: last undo"]
    D -->|"undo: apply it backwards"| U
    U -->|"redo: apply it again"| D
```

Somebody types `one two`, presses undo, types ` three`, and then tries redo:

| Action | Text | done | undone |
|---|---|---|---|
| type `one two` | one two | "one", " two" | |
| undo | one | "one" | " two" |
| type ` three` | one three | "one", " three" | *cleared* |
| redo | one three | "one", " three" | nothing to repeat |

Why must the second stack be cleared? The step " two" says "at place 3, insert ' two'". It was written for the text `one`. In the new text, place 3 is somewhere else in meaning, and repeating it would give `one two three`, a text that nobody has written.

**4. Code**

```python
from collections import deque
from dataclasses import dataclass


@dataclass(frozen=True)
class Edit:
    """At position `at`, the text `removed` was replaced by `inserted`."""
    at: int
    removed: str
    inserted: str

    def reversed(self) -> "Edit":
        return Edit(self.at, self.inserted, self.removed)


@dataclass(frozen=True)
class Step:
    """Everything that one undo takes back, and the selection before and after it."""
    edits: tuple[Edit, ...]
    before: tuple[int, int]                       # (start, end); both are equal if nothing is selected
    after: tuple[int, int]


class History:
    """Two stacks: steps that can be taken back, and steps that can be repeated."""

    def __init__(self, limit: int = 1000) -> None:
        self._done: deque[Step] = deque(maxlen=limit)      # a full deque drops the oldest step by itself
        self._undone: list[Step] = []
        self._open = False                                 # may typed text still join the last step?

    def add(self, step: Step, typing: bool, starts_word: bool) -> None:
        self._undone.clear()
        if typing and self._open and not starts_word:
            last = self._done.pop()
            step = Step(last.edits + step.edits, last.before, step.after)
        self._done.append(step)
        self._open = typing

    def close(self) -> None:
        """The next change is a step of its own."""
        self._open = False

    def undo(self) -> Step | None:
        self.close()
        if not self._done:
            return None
        self._undone.append(self._done.pop())
        return self._undone[-1]

    def redo(self) -> Step | None:
        self.close()
        if not self._undone:
            return None
        self._done.append(self._undone.pop())
        return self._done[-1]


class Editor:
    def __init__(self, text: str = "", history: History | None = None) -> None:
        self.text = text
        self.selection = (len(text), len(text))
        self._clipboard = ""
        self._history = history or History()

    def select(self, start: int, end: int | None = None) -> None:
        """Selects start..end, or only moves the cursor."""
        end = start if end is None else end
        if not 0 <= start <= end <= len(self.text):
            raise ValueError(f"no such place: {start}..{end}")
        self.selection = (start, end)
        self._history.close()

    def type(self, letter: str) -> None:
        self._replace_selection(letter, typing=True)

    def backspace(self) -> None:
        start, end = self.selection
        if start == end and start > 0:
            before, self.selection = self.selection, (start - 1, end)
            self._replace_selection("", before=before)
        else:
            self._replace_selection("")

    def copy(self) -> None:
        start, end = self.selection
        if start < end:
            self._clipboard = self.text[start:end]

    def cut(self) -> None:
        self.copy()
        self._replace_selection("")

    def paste(self) -> None:
        self._replace_selection(self._clipboard)

    def replace_all(self, old: str, new: str) -> int:
        places, at = [], self.text.find(old) if old else -1
        while at >= 0:
            places.append(at)
            at = self.text.find(old, at + len(old))
        if places and old != new:
            edits = tuple(Edit(place, old, new) for place in reversed(places))      # from the end, so that places stay right
            cursor = places[0] + len(new)
            self._do(Step(edits, self.selection, (cursor, cursor)))
        return len(places)

    def undo(self) -> bool:
        step = self._history.undo()
        if step:
            for edit in reversed(step.edits):
                self._apply(edit.reversed())
            self.selection = step.before
        return step is not None

    def redo(self) -> bool:
        step = self._history.redo()
        if step:
            self._run(step)
        return step is not None

    def _replace_selection(self, new: str, typing: bool = False, before: tuple[int, int] | None = None) -> None:
        start, end = self.selection
        removed, cursor = self.text[start:end], start + len(new)
        if removed or new:                                 # an empty change must not fill the history
            self._do(Step((Edit(start, removed, new),), before or self.selection, (cursor, cursor)), typing)

    def _do(self, step: Step, typing: bool = False) -> None:
        starts_word = step.edits[0].inserted.isspace()
        self._run(step)
        self._history.add(step, typing, starts_word)

    def _run(self, step: Step) -> None:
        for edit in step.edits:
            self._apply(edit)
        self.selection = step.after

    def _apply(self, edit: Edit) -> None:
        """The only place that changes the text."""
        end = edit.at + len(edit.removed)
        assert self.text[edit.at:end] == edit.removed, "the history doesn't fit the text"
        self.text = self.text[:edit.at] + edit.inserted + self.text[end:]
```

*The method `_apply`* is the only place that changes the text. Its `assert` compares what the edit wants to remove with what is really there. If a step is ever lost or applied twice, the program stops at this line, and not ten steps later with a scrambled text.

*Joining letters to words* needs only one boolean, `_open`. It means "the last step was typed, and nothing has happened since". Selecting, moving the cursor, undo and redo close it. Every change that isn't typed closes it too, because `add` stores the value of `typing`. A space opens a new step, so `to be or` consists of "to", " be" and " or".

*Replace all* works from the last place to the first. If you start at the front, the first replacement moves all later places, and the positions are wrong. Undo goes through the edits in the opposite order, so there, too, each position is right when its turn comes.

*Costs:* each change builds a new string, so one letter costs O(n) for a text of n letters. For a few hundred kilobytes nobody notices. The history stores only what has changed. It could be smaller still: the edits of a word can be merged into one, "at 3, insert ' two'", when the word ends.

**5. Tests**

```python
import random


def typed(text: str, editor: Editor | None = None) -> Editor:
    editor = editor or Editor()
    for letter in text:
        editor.type(letter)
    return editor


def test_undo_takes_back_words_not_letters():
    editor = typed("to be or")
    texts = []
    while editor.undo():
        texts.append(editor.text)
    assert texts == ["to be", "to", ""] and not editor.undo()
    assert editor.redo() and editor.redo() and editor.text == "to be"


def test_new_text_after_undo_ends_redo():
    editor = typed("one two")
    editor.undo()
    typed(" three", editor)
    assert editor.text == "one three" and not editor.redo()


def test_moving_the_cursor_ends_the_word():
    editor = typed("bc")
    editor.select(0)
    typed("a", editor)
    assert editor.text == "abc" and editor.undo() and editor.text == "bc"


def test_cut_and_paste_with_selection():
    editor = Editor("first second")
    editor.select(0, 6)
    editor.cut()
    editor.select(6)
    editor.paste()
    assert editor.text == "secondfirst " and editor.selection == (12, 12)
    editor.undo()
    editor.undo()
    assert editor.text == "first second" and editor.selection == (0, 6)     # selected again, as before the cut


def test_replace_all_is_one_step():
    editor = Editor("a cat, a catalogue, a dog")
    assert editor.replace_all("cat", "horse") == 2 and editor.text == "a horse, a horsealogue, a dog"
    assert editor.replace_all("zebra", "x") == 0 and editor.replace_all("", "x") == 0
    assert editor.undo() and editor.text == "a cat, a catalogue, a dog" and not editor.undo()


def test_backspace_and_empty_actions():
    editor = typed("ab")
    editor.backspace()
    assert editor.text == "a" and editor.undo() and editor.selection == (2, 2)
    empty = Editor()
    empty.backspace()
    empty.cut()
    empty.paste()
    assert not empty.undo()                                # nothing happened, so there is nothing to take back


def test_history_has_a_limit():
    editor = typed("a b c d e", Editor(history=History(limit=2)))
    while editor.undo():
        pass
    assert editor.text == "a b c"


def test_random_actions_can_be_taken_back_completely():
    rng, steps = random.Random(42), []
    for _ in range(300):
        editor = Editor("the quick brown fox")
        for _ in range(60):
            action = rng.choice(["type"] * 5 + ["select", "select", "backspace", "copy", "cut", "paste", "replace", "undo", "redo"])
            if action == "type":
                editor.type(rng.choice("abc \n"))
            elif action == "select":
                editor.select(*sorted(rng.choices(range(len(editor.text) + 1), k=2)))
            elif action == "replace":
                editor.replace_all(rng.choice(["a", "b ", "the"]), rng.choice(["", "xy", "a"]))
            else:
                getattr(editor, action)()
        while editor.redo():
            pass
        back = [(editor.text, editor.selection)]
        while editor.undo():
            back.append((editor.text, editor.selection))
        assert editor.text == "the quick brown fox"
        forward = [editor.text]
        while editor.redo():
            forward.append(editor.text)
        assert forward == [text for text, _ in reversed(back)]
        steps.append(len(back) - 1)
    print(f"300 documents, {min(steps)} to {max(steps)} steps each")


for name, test in list(globals().items()):
    if name.startswith("test_"):
        test()
        print("passed:", name.removeprefix("test_").replace("_", " "))
```

```text
passed: undo takes back words not letters
passed: new text after undo ends redo
passed: moving the cursor ends the word
passed: cut and paste with selection
passed: replace all is one step
passed: backspace and empty actions
passed: history has a limit
300 documents, 9 to 32 steps each
passed: random actions can be taken back completely
```

The last test is the most valuable one. It makes 60 random actions in each of 300 documents, takes everything back, and compares with the start. Then it repeats everything and compares each text on the way. It contains no expected text at all, so it costs one minute to write, and it covers combinations that nobody thinks of, such as "replace all, undo, cut, undo, redo".

Do the tests notice mistakes? We broke the code in eight ways, for example: redo isn't cleared, the edits aren't taken back in reverse order, a cut without a selection is stored. Each time at least one test failed.

**6. The task changes**

| Wish | What changes | What stays |
|---|---|---|
| a file of 1 GB | the text becomes a class with `replace(at, length, new)` and another structure inside (question 1) | `Edit`, `Step`, `History` |
| a star for "not saved" | the editor remembers which step was the last one when it saved (question 2) | everything else |
| a pause of 2 seconds ends a word | `_open` becomes a time: letters join only if the last one is recent. The clock comes from outside, as in [LD-02](LD-02_library.md) | the stacks |
| bold and colours | an edit replaces pieces of *formatted* text; "make bold" replaces "word" by "**word**" in the same place | undo, redo, the limit |
| macros: record and play | record the **method calls** (`type`, `select` …), not the steps. A step contains fixed places, and a macro should work at the cursor | the history sees normal steps |

**7. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| store changes | store the whole text after each step (*snapshot*) | small data, or changes that are hard to take back. For 100 kB of text, 1,000 snapshots need 100 MB. The steps for 1,000 typed words need about 1 MB in our measurement, although we keep one small object per letter |
| one `Edit` for all actions | a command class per action, as in [lesson 02](../04-low-level-design/02_patterns_in_interviews.ipynb) | if actions change different kinds of things: text, pictures, page size |
| limit by number of steps | limit by size | if somebody pastes 50 MB a hundred times |
| a new change deletes the redo steps | keep them as a second branch (*undo tree*, as in Vim) | for people who experiment a lot; harder to explain and to show |
</details>

## Follow-up questions

**Q1. The file has 1 GB. What is wrong with your string, and what do you use instead?**

<details><summary>Answer</summary>

Each letter copies the whole text, 1 GB per key press. I keep the interface `replace(at, length, new)` and change the inside. Three structures are common. A **gap buffer** has free space at the cursor, so typing there costs O(1), and moving the cursor far away copies a part. A **piece table** never changes the original file. It keeps a list of pieces such as "original 0 to 5,000, then added text 0 to 12, then original from 5,000". An edit splits one piece. With the pieces in a balanced tree, an edit costs O(log n) for n pieces, and the file can even stay on disk. Visual Studio Code uses such a tree. A **rope** is a tree of short strings, which is also good for cutting and joining large parts. For a normal editor I'd choose the piece tree, and my history doesn't notice the change.
</details>

**Q2. The title should show a star if the text has unsaved changes. Undo back to the saved state should remove the star. How?**

<details><summary>Answer</summary>

Not with a boolean `changed`, because undo can't switch it back correctly. On saving, I remember the step on top of `done` (or "none"). The text is unsaved if the top of `done` is a different object now. So undo and redo move the star by themselves. Two traps: saving must call `close()`, otherwise the next letter joins the saved step. And steps can disappear: if somebody saves, goes back with undo and types something new, the saved step is gone. Then the star stays until the next save, which is right, because the saved text can't be reached with undo or redo any more. The limit of the history needs the same care: "none" must only count as saved if no step was dropped.
</details>

**Q3. Ana and Ben write in the same text. Ana presses undo. What should happen?**

<details><summary>Answer</summary>

She expects that *her* last step disappears, not Ben's. So each person needs a history of their own. But then a step is no longer on top of the text: Ben has typed 10 letters before it, and the stored place is wrong by 10. Before I take Ana's step back, its places must be moved by all later changes of the others. That is the same calculation that makes shared writing possible at all, operational transformation, or I give each letter a fixed identity (CRDT) instead of a position. This is the topic of [DP-04 — Collaborative editor](DP-04_collaborative_editor_google_docs.md). My `assert` in `_apply` would notice the wrong place in most cases, but it can't repair it.
</details>

## More practice

- [LeetCode 2296 — Design a Text Editor](https://leetcode.com/problems/design-a-text-editor/) (Hard) — cursor, typing and deleting without undo; two stacks for the text left and right of the cursor.
- [LeetCode 1472 — Design Browser History](https://leetcode.com/problems/design-browser-history/) (Medium) — back and forward are undo and redo, with the same rule for clearing.
- [Text Buffer Reimplementation (Visual Studio Code, 2018)](https://code.visualstudio.com/blogs/2018/03/23/text-buffer-reimplementation) — why an array of lines was too slow, and how the piece tree works, with measurements.
- [Game Programming Patterns — Command](https://gameprogrammingpatterns.com/command.html) — undo and redo in games, with one list and a pointer instead of two stacks.
