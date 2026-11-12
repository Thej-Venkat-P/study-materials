"""Tests for the percent-format ⇄ notebook converter."""

import nbformat

import nbtool

SAMPLE = """# %% [markdown]
# # Title
#
# Some *markdown* with `code`.

# %%
x = 1
print(x)

# %% [markdown]
# <details><summary>Solution</summary>
#
# answer
# </details>
"""


def test_percent_to_notebook_cells():
    nb = nbtool.percent_to_notebook(SAMPLE)
    assert [c.cell_type for c in nb.cells] == ["markdown", "code", "markdown"]
    assert nb.cells[0].source == "# Title\n\nSome *markdown* with `code`."
    assert nb.cells[1].source == "x = 1\nprint(x)"
    assert nb.metadata["kernelspec"]["name"] == "python3"
    nbformat.validate(nb)


def test_round_trip_preserves_sources():
    nb1 = nbtool.percent_to_notebook(SAMPLE)
    nb2 = nbtool.percent_to_notebook(nbtool.notebook_to_percent(nb1))
    assert [(c.cell_type, c.source) for c in nb1.cells] == [(c.cell_type, c.source) for c in nb2.cells]


def test_build_and_extract_files(tmp_path):
    src = tmp_path / "lesson.py"
    src.write_text(SAMPLE)
    out = nbtool.build(src, None)
    assert out.suffix == ".ipynb" and len(nbformat.read(out, as_version=4).cells) == 3
    back = nbtool.extract(out, tmp_path / "again.py")
    assert "# %% [markdown]" in back.read_text()


def test_cell_tags_round_trip():
    import nbtool

    text = '# %% [markdown]\n# Title\n\n# %% tags=["raises-exception"]\n1 / 0\n\n# %%\nprint("ok")\n'
    nb = nbtool.percent_to_notebook(text)
    assert nb.cells[1].metadata["tags"] == ["raises-exception"]
    assert "tags" not in nb.cells[2].metadata
    assert '# %% tags=["raises-exception"]\n1 / 0' in nbtool.notebook_to_percent(nb)
