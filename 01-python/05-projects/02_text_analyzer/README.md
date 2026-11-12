# Project 02 — text analyser

A command-line tool that reads a text file and reports what is in it: how many characters,
words, sentences and paragraphs; the most common words (with common "stop-words" such as
*the* and *and* left out); and every e-mail-like and URL-like string. It can print the
numbers as JSON and save a bar chart of the top words. The guided build-up is the notebook
[`../02_text_analyzer.ipynb`](../02_text_analyzer.ipynb); this folder holds the finished program.

| File | What it is |
|---|---|
| `text_analyzer.py` | the program: reading, regular expressions, `Counter`, the report, the chart, `argparse` |
| `sample.txt` | an invented community newsletter to try it on |
| `tests/test_text_analyzer.py` | pytest tests; every file they create lives in pytest's temporary `tmp_path` folder |
| `tests/conftest.py` | puts this folder on `sys.path` so the tests can `import text_analyzer` |

## Run it

From this folder, with the course's virtual environment active:

```bash
python text_analyzer.py sample.txt                   # the report
python text_analyzer.py sample.txt --top 5           # only the 5 most common words
python text_analyzer.py sample.txt --json            # the same numbers as JSON
python text_analyzer.py sample.txt --chart top.png   # also save a bar chart (needs matplotlib)
python text_analyzer.py --help
```

The beginning of the report for `sample.txt`:

```text
Report for sample.txt
  characters              1291
  words                    193
  unique words             114
  sentences                 22
  ...
Top 10 words (stop-words removed):
   1. repair          8  ####################
   2. bike            5  ############
```

Exit status: `0` success, `1` the file could not be read (missing, a folder, not UTF-8),
`2` the command line itself was wrong (for example `--top 0`).

Known limitation: sentences are split with a one-line rule (". ! or ? followed by a space"),
so abbreviations such as "Dr." or "e.g." count as sentence ends.

## Test it

From the repository root:

```bash
python -m pytest "01-python/05-projects/02_text_analyzer" -q -p no:cacheprovider
```
