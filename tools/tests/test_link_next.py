"""Tests for link_next: "**Next:**" lines across notebook and markdown lessons."""

from pathlib import Path

import nbformat

import link_next


def notebook(path: Path, *markdown: str) -> None:
    nb = nbformat.v4.new_notebook()
    nb.cells = [nbformat.v4.new_markdown_cell(m) for m in markdown]
    nbformat.write(nb, path)


def test_links_mixed_notebook_and_markdown_lessons(tmp_path):
    section = tmp_path / "01-section"
    section.mkdir()
    notebook(section / "01_first.ipynb", "# First — intro", "**Next:** lesson 02.")
    (section / "02_second.md").write_text("# Second — middle\n\nBody.\n\n**Next:** lesson 03.\n")
    notebook(section / "02_second_lab.ipynb", "# Lab", "**Next:** back to the lesson.")
    notebook(section / "03_third.ipynb", "# Third", "**Next:** the end.")

    assert link_next.link(tmp_path) == 2

    first = nbformat.read(section / "01_first.ipynb", as_version=4)
    assert first.cells[-1].source == "**Next:** [lesson 02 — Second](02_second.md)."
    second = (section / "02_second.md").read_text()
    assert second.endswith("**Next:** [lesson 03 — Third](03_third.ipynb).\n")
    lab = nbformat.read(section / "02_second_lab.ipynb", as_version=4)
    assert lab.cells[-1].source == "**Next:** back to the lesson."  # labs are skipped
    assert link_next.link(tmp_path) == 0  # idempotent


def test_standalone_lab_is_a_lesson(tmp_path):
    section = tmp_path / "01-section"
    section.mkdir()
    (section / "01_first.md").write_text("# First\n\n**Next:** lesson 02.\n")
    notebook(section / "02_sockets_lab.ipynb", "# Sockets lab", "**Next:** lesson 03.")  # no 02 lesson beside it
    (section / "03_third.md").write_text("# Third\n\n**Next:** the end.\n")

    assert link_next.link(tmp_path) == 2
    assert (section / "01_first.md").read_text().endswith("**Next:** [lesson 02 — Sockets lab](02_sockets_lab.ipynb).\n")
