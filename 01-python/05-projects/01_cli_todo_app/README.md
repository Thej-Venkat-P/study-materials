# Project 01 — command-line to-do app

A to-do list you use from the terminal. Tasks are stored in a JSON file, so they are still
there the next time you run the program. The guided build-up is the notebook
[`../01_cli_todo_app.ipynb`](../01_cli_todo_app.ipynb); this folder holds the finished program.

| File | What it is |
|---|---|
| `todo.py` | the program: storage (JSON, write-then-rename), operations on the task list, `argparse` command line |
| `tests/test_todo.py` | pytest tests; every file they create lives in pytest's temporary `tmp_path` folder |
| `tests/conftest.py` | puts this folder on `sys.path` so the tests can `import todo` |

## Run it

From this folder, with the course's virtual environment active:

```bash
python todo.py add "Buy milk"          # Added task 1: Buy milk
python todo.py add "Write report"      # Added task 2: Write report
python todo.py done 1                  # Completed task 1: Buy milk
python todo.py list                    #   1 [x] Buy milk / 2 [ ] Write report
python todo.py list --pending          #   2 [ ] Write report
python todo.py remove 1                # Removed task 1: Buy milk
python todo.py --file work.json list   # a second, separate list
python todo.py --help                  # every command and option
```

Without `--file`, tasks go to `tasks.json` in the folder you run the command from.
Exit status: `0` success, `1` the command failed (unknown id, empty title, unreadable file),
`2` the command line itself was wrong (reported by `argparse`).

## Test it

From the repository root:

```bash
python -m pytest "01-python/05-projects/01_cli_todo_app" -q -p no:cacheprovider
```
