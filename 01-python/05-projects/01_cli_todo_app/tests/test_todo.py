"""Tests for todo.py. Every test that touches a file uses pytest's ``tmp_path`` folder."""

import json

import pytest

import todo

# ── operations ─────────────────────────────────────────────────────────────────────────


def test_add_gives_increasing_ids_and_strips_the_title():
    tasks = []
    first = todo.add_task(tasks, "  Buy milk ")
    second = todo.add_task(tasks, "Write report")
    assert first == {"id": 1, "title": "Buy milk", "done": False}
    assert second["id"] == 2
    assert len(tasks) == 2


def test_new_ids_follow_the_largest_existing_id():
    tasks = []
    for title in ["a", "b", "c"]:
        todo.add_task(tasks, title)
    todo.remove_task(tasks, 3)
    todo.remove_task(tasks, 1)
    assert todo.add_task(tasks, "d")["id"] == 3  # largest remaining id (2) + 1


@pytest.mark.parametrize("title", ["", "   ", "\t\n"])
def test_a_blank_title_is_rejected(title):
    with pytest.raises(ValueError, match="needs a title"):
        todo.add_task([], title)


@pytest.mark.parametrize("operation", [todo.complete_task, todo.remove_task])
def test_unknown_ids_raise_task_not_found(operation):
    tasks = [{"id": 1, "title": "a", "done": False}]
    with pytest.raises(todo.TaskNotFoundError, match="no task with id 7"):
        operation(tasks, 7)
    assert tasks == [{"id": 1, "title": "a", "done": False}]  # nothing changed


def test_complete_marks_only_that_task():
    tasks = [{"id": 1, "title": "a", "done": False}, {"id": 2, "title": "b", "done": False}]
    todo.complete_task(tasks, 2)
    assert [t["done"] for t in tasks] == [False, True]


@pytest.mark.parametrize(
    ("tasks", "pending_only", "expected"),
    [
        ([], False, "No tasks."),
        ([{"id": 1, "title": "a", "done": True}], True, "Nothing left to do."),
        ([{"id": 1, "title": "a", "done": True}], False, "  1 [x] a"),
        ([{"id": 12, "title": "b", "done": False}], False, " 12 [ ] b"),
    ],
)
def test_format_tasks(tasks, pending_only, expected):
    assert todo.format_tasks(tasks, pending_only) == expected


# ── storage ────────────────────────────────────────────────────────────────────────────


def test_a_missing_file_means_no_tasks(tmp_path):
    assert todo.load_tasks(tmp_path / "nothing.json") == []


def test_save_then_load_round_trip_leaves_no_temporary_file(tmp_path):
    path = tmp_path / "tasks.json"
    tasks = [{"id": 1, "title": "café ☕", "done": False}]
    todo.save_tasks(path, tasks)
    assert todo.load_tasks(path) == tasks
    assert [p.name for p in tmp_path.iterdir()] == ["tasks.json"]


@pytest.mark.parametrize("content", ['{"id": 1}', "[1, 2", ""])
def test_a_file_that_is_not_a_task_list_raises_value_error(tmp_path, content):
    path = tmp_path / "tasks.json"
    path.write_text(content, encoding="utf-8")
    with pytest.raises(ValueError):
        todo.load_tasks(path)


# ── command line ───────────────────────────────────────────────────────────────────────


def test_parser_reads_sub_commands_and_converts_ids():
    args = todo.build_parser().parse_args(["--file", "w.json", "done", "3"])
    assert (args.file, args.command, args.id) == ("w.json", "done", 3)


def test_parser_without_a_command_exits_with_status_2(capsys):
    with pytest.raises(SystemExit) as info:
        todo.build_parser().parse_args([])
    assert info.value.code == 2
    assert "required" in capsys.readouterr().err


def test_a_full_session_through_main(tmp_path, capsys):
    file = str(tmp_path / "tasks.json")
    assert todo.main(["--file", file, "add", "Buy milk"]) == 0
    assert todo.main(["--file", file, "add", "Write report"]) == 0
    assert todo.main(["--file", file, "done", "1"]) == 0
    assert todo.main(["--file", file, "list", "--pending"]) == 0
    out = capsys.readouterr().out.splitlines()
    assert out == ["Added task 1: Buy milk", "Added task 2: Write report", "Completed task 1: Buy milk", "  2 [ ] Write report"]
    saved = json.loads((tmp_path / "tasks.json").read_text(encoding="utf-8"))
    assert [t["done"] for t in saved] == [True, False]


def test_main_reports_errors_on_stderr_with_status_1(tmp_path, capsys):
    file = tmp_path / "tasks.json"
    assert todo.main(["--file", str(file), "remove", "9"]) == 1
    captured = capsys.readouterr()
    assert captured.out == ""
    assert captured.err == "error: no task with id 9\n"
    assert not file.exists()  # a failed command saves nothing
