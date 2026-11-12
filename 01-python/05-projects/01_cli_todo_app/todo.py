"""A small to-do list manager for the command line.

Tasks are kept in a JSON file (``tasks.json`` in the current folder unless ``--file`` says
otherwise)::

    python todo.py add "Buy milk"           # add a task
    python todo.py list                     # show every task
    python todo.py list --pending           # only the tasks that are not done
    python todo.py done 1                   # mark task 1 as done
    python todo.py remove 1                 # delete task 1
    python todo.py --file work.json list    # use another file

Each task is a dictionary ``{"id": 1, "title": "Buy milk", "done": False}``; the file holds a
JSON list of them. The program has three layers:

* storage    -- ``load_tasks`` / ``save_tasks`` turn the file into a list and back;
* operations -- ``add_task``, ``complete_task``, ``remove_task``, ``format_tasks`` work on
  that list and know nothing about files or the command line;
* interface  -- ``build_parser`` and ``main`` connect the operations to ``argparse``.

Because of that split, every function can be imported and tested on its own.
"""

import argparse
import json
import os
import sys
from pathlib import Path

DEFAULT_FILE = "tasks.json"


class TaskNotFoundError(LookupError):
    """Raised when no task has the requested id."""


# ── storage ────────────────────────────────────────────────────────────────────────────


def load_tasks(path: str | Path) -> list[dict]:
    """Return the list of tasks stored in ``path``.

    A file that doesn't exist yet simply means "no tasks". A file whose content is not a
    JSON list raises ``ValueError`` (``json.JSONDecodeError`` is a ``ValueError`` too).
    """
    path = Path(path)
    if not path.exists():
        return []
    with open(path, encoding="utf-8") as f:
        tasks = json.load(f)
    if not isinstance(tasks, list):
        raise ValueError(f"{path.name} does not contain a list of tasks")
    return tasks


def save_tasks(path: str | Path, tasks: list[dict]) -> None:
    """Write ``tasks`` to ``path`` as indented JSON.

    The data is written to a temporary file next to the real one and then renamed over it,
    so a crash in the middle of writing can never leave a half-written task file behind.
    """
    path = Path(path)
    tmp = path.with_name(path.name + ".tmp")
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(tasks, f, indent=2)
        f.write("\n")
    os.replace(tmp, path)  # atomic: the file is either the old version or the new one


# ── operations on the list of tasks ────────────────────────────────────────────────────


def add_task(tasks: list[dict], title: str) -> dict:
    """Append a new, not-done task and return it.

    The new id is the largest existing id + 1, so no two tasks ever share an id and no
    task is renumbered (only the id of a removed *last* task can come back).
    """
    title = title.strip()
    if not title:
        raise ValueError("a task needs a title")
    new_id = max((t["id"] for t in tasks), default=0) + 1
    task = {"id": new_id, "title": title, "done": False}
    tasks.append(task)
    return task


def find_task(tasks: list[dict], task_id: int) -> dict:
    """Return the task with id ``task_id`` or raise ``TaskNotFoundError``."""
    for task in tasks:
        if task["id"] == task_id:
            return task
    raise TaskNotFoundError(f"no task with id {task_id}")


def complete_task(tasks: list[dict], task_id: int) -> dict:
    """Mark a task as done and return it."""
    task = find_task(tasks, task_id)
    task["done"] = True
    return task


def remove_task(tasks: list[dict], task_id: int) -> dict:
    """Remove a task from the list and return it."""
    task = find_task(tasks, task_id)
    tasks.remove(task)
    return task


def format_tasks(tasks: list[dict], pending_only: bool = False) -> str:
    """Return the tasks as text, one per line, e.g. ``  2 [x] Write report``."""
    shown = [t for t in tasks if not (pending_only and t["done"])]
    if not shown:
        return "Nothing left to do." if tasks else "No tasks."
    return "\n".join(f"{t['id']:>3} [{'x' if t['done'] else ' '}] {t['title']}" for t in shown)


# ── command line ───────────────────────────────────────────────────────────────────────


def build_parser() -> argparse.ArgumentParser:
    """Describe the command line: a global ``--file`` option and four sub-commands."""
    parser = argparse.ArgumentParser(prog="todo.py", description="A tiny to-do list kept in a JSON file.")
    parser.add_argument("--file", default=DEFAULT_FILE, help=f"task file to use (default: {DEFAULT_FILE})")
    commands = parser.add_subparsers(dest="command", required=True, metavar="COMMAND")

    add = commands.add_parser("add", help="add a task")
    add.add_argument("title", help="what needs doing")

    show = commands.add_parser("list", help="show the tasks")
    show.add_argument("--pending", action="store_true", help="hide tasks that are done")

    done = commands.add_parser("done", help="mark a task as done")
    done.add_argument("id", type=int, help="the task's number")

    remove = commands.add_parser("remove", help="delete a task")
    remove.add_argument("id", type=int, help="the task's number")
    return parser


def main(argv: list[str] | None = None) -> int:
    """Run one command and return the exit status (0 = success, 1 = the command failed).

    ``argv`` defaults to the real command line; tests pass a list of strings instead.
    Invalid command lines are handled by ``argparse``, which exits with status 2.
    """
    args = build_parser().parse_args(argv)
    try:
        tasks = load_tasks(args.file)
        match args.command:
            case "add":
                task = add_task(tasks, args.title)
                print(f"Added task {task['id']}: {task['title']}")
            case "list":
                print(format_tasks(tasks, pending_only=args.pending))
                return 0  # nothing changed, nothing to save
            case "done":
                task = complete_task(tasks, args.id)
                print(f"Completed task {task['id']}: {task['title']}")
            case "remove":
                task = remove_task(tasks, args.id)
                print(f"Removed task {task['id']}: {task['title']}")
        save_tasks(args.file, tasks)
    except (TaskNotFoundError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
