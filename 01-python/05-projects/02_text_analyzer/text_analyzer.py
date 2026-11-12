"""Analyse a plain-text file: counts, most common words, e-mail addresses, URLs and a chart.

    python text_analyzer.py sample.txt                  # a report on the terminal
    python text_analyzer.py sample.txt --top 5          # list the 5 most common words
    python text_analyzer.py sample.txt --chart top.png  # also save a bar chart of the top words
    python text_analyzer.py sample.txt --json           # the numbers as JSON, for other programs

The work is done by small functions that take a string and return plain data, so each one can
be imported and tested on its own::

    read_text ─┬─ find_emails, find_urls ─────────────────────────┐
               ├─ strip_patterns → tokenize → top_words ──────────┼─ analyse → format_report
               └─ split_paragraphs → split_sentences ─────────────┘          → JSON, save_chart
"""

import argparse
import json
import re
import sys
from collections import Counter
from pathlib import Path

LETTERS = r"[^\W\d_]+"  # one or more letters in any alphabet: \w without digits and underscore
WORD_RE = re.compile(rf"{LETTERS}(?:'{LETTERS})*")  # words, keeping inner apostrophes: don't, o'clock
EMAIL_RE = re.compile(r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+")  # name@domain.tld, e-mail-like only
URL_RE = re.compile(r"https?://\S+")  # http(s):// up to the next whitespace
SENTENCE_BREAK_RE = re.compile(r"(?<=[.!?])\s+")  # whitespace that follows . ! or ?
PARAGRAPH_BREAK_RE = re.compile(r"\n\s*\n")  # a blank line (possibly containing spaces)
TRAILING_PUNCTUATION = ".,;:!?)'\""

STOPWORDS = frozenset(
    """a about after all also am an and are as at be been but by can can't could did do does
    don't for from had has have he her his how i i'm if in into is isn't it it's its just me
    more my no not of on one or our out she so some than that the their them then there these
    they this to too up us was we were what when which who will with would you your""".split()
)


# ── reading ────────────────────────────────────────────────────────────────────────────


def read_text(path: str | Path) -> str:
    """Read a UTF-8 text file (a leading byte-order mark is ignored) and normalise it.

    Line endings become ``\\n`` (Python's text mode does that) and typographic apostrophes
    (’) become plain ones ('), so that "don’t" and "don't" count as the same word.
    """
    text = Path(path).read_text(encoding="utf-8-sig")
    return text.replace("’", "'")


# ── patterns ───────────────────────────────────────────────────────────────────────────


def find_emails(text: str) -> list[str]:
    """Return the e-mail-like strings in ``text``, without repeats, in order of appearance."""
    return list(dict.fromkeys(EMAIL_RE.findall(text)))


def find_urls(text: str) -> list[str]:
    """Return the http(s) URLs in ``text`` without repeats; punctuation after a URL is dropped."""
    return list(dict.fromkeys(url.rstrip(TRAILING_PUNCTUATION) for url in URL_RE.findall(text)))


def strip_patterns(text: str) -> str:
    """Replace URLs and e-mail addresses by a space, so their parts aren't counted as words."""
    return EMAIL_RE.sub(" ", URL_RE.sub(" ", text))


# ── words and sentences ────────────────────────────────────────────────────────────────


def tokenize(text: str) -> list[str]:
    """Return the words of ``text`` in lower case. Numbers and punctuation are not words."""
    return WORD_RE.findall(text.lower())


def split_paragraphs(text: str) -> list[str]:
    """Return the paragraphs (separated by blank lines), each squeezed onto one line."""
    return [" ".join(part.split()) for part in PARAGRAPH_BREAK_RE.split(text) if part.strip()]


def split_sentences(text: str) -> list[str]:
    """Split ``text`` into sentences: a sentence ends with . ! or ? followed by whitespace.

    Each paragraph is split separately, so a heading without a full stop is a sentence of its
    own. Abbreviations such as "Dr." or "e.g." are wrongly treated as sentence ends; that is the
    price of a one-line rule (language libraries such as spaCy do better).
    """
    sentences = []
    for paragraph in split_paragraphs(text):
        sentences.extend(SENTENCE_BREAK_RE.split(paragraph))
    return sentences


def top_words(words: list[str], n: int = 10, stopwords: frozenset[str] = STOPWORDS) -> list[tuple[str, int]]:
    """Return the ``n`` most common words that are not stop-words, as (word, count) pairs.

    Words with equal counts keep the order in which they first appeared in the text.
    """
    return Counter(w for w in words if w not in stopwords).most_common(n)


# ── the summary ────────────────────────────────────────────────────────────────────────


def analyse(text: str, top: int = 10) -> dict:
    """Return every statistic of ``text`` in one dictionary of plain values (JSON-ready)."""
    words = tokenize(strip_patterns(text))
    sentences = split_sentences(text)
    return {
        "characters": len(text),
        "words": len(words),
        "unique_words": len(set(words)),
        "sentences": len(sentences),
        "paragraphs": len(split_paragraphs(text)),
        "avg_word_length": round(sum(len(w) for w in words) / len(words), 2) if words else 0.0,
        "avg_sentence_length": round(len(words) / len(sentences), 2) if sentences else 0.0,
        "top_words": top_words(words, top),
        "emails": find_emails(text),
        "urls": find_urls(text),
    }


def format_report(stats: dict, name: str = "text") -> str:
    """Return the statistics as a human-readable report with a small text bar chart."""
    rows = [("characters", "characters"), ("words", "words"), ("unique words", "unique_words"),
            ("sentences", "sentences"), ("paragraphs", "paragraphs"),
            ("avg word length", "avg_word_length"), ("avg sentence length", "avg_sentence_length")]
    lines = [f"Report for {name}"]
    lines += [f"  {label:<20}{stats[key]:>8}" for label, key in rows]
    if stats["top_words"]:
        lines.append(f"Top {len(stats['top_words'])} words (stop-words removed):")
        biggest = stats["top_words"][0][1]
        for rank, (word, count) in enumerate(stats["top_words"], start=1):
            lines.append(f"  {rank:>2}. {word:<14}{count:>3}  {'#' * round(20 * count / biggest)}")
    lines.append(f"E-mail addresses ({len(stats['emails'])}): {', '.join(stats['emails']) or 'none'}")
    lines.append(f"URLs ({len(stats['urls'])}): {', '.join(stats['urls']) or 'none'}")
    return "\n".join(lines)


def save_chart(top: list[tuple[str, int]], path: str | Path, title: str = "Most common words") -> None:
    """Save a horizontal bar chart of (word, count) pairs as an image file (PNG, SVG, ...)."""
    from matplotlib.figure import Figure  # imported here: only --chart needs matplotlib

    fig = Figure(figsize=(8, 1.5 + 0.4 * len(top)))
    ax = fig.subplots()
    ax.barh([w for w, _ in reversed(top)], [c for _, c in reversed(top)], color="#0072B2")
    ax.set_xlabel("occurrences")
    ax.set_title(title)
    fig.tight_layout()
    fig.savefig(path, dpi=100)


# ── command line ───────────────────────────────────────────────────────────────────────


def positive_int(text: str) -> int:
    """argparse type: an integer of at least 1."""
    value = int(text)
    if value < 1:
        raise argparse.ArgumentTypeError(f"must be at least 1, got {value}")
    return value


def build_parser() -> argparse.ArgumentParser:
    """Describe the command line: a file, and the options --top, --chart and --json."""
    parser = argparse.ArgumentParser(prog="text_analyzer.py", description="Count words, sentences and patterns in a text file.")
    parser.add_argument("file", help="the text file to analyse (UTF-8)")
    parser.add_argument("--top", type=positive_int, default=10, help="how many common words to list (default: 10)")
    parser.add_argument("--chart", metavar="IMAGE", help="also save a bar chart of the top words to this file")
    parser.add_argument("--json", action="store_true", help="print the results as JSON instead of a report")
    return parser


def main(argv: list[str] | None = None) -> int:
    """Analyse one file; return the exit code (0 = success, 1 = the file could not be read)."""
    args = build_parser().parse_args(argv)
    name = Path(args.file).name
    try:
        text = read_text(args.file)
    except OSError as error:  # missing file, a folder, no permission, ...
        print(f"error: cannot read {args.file}: {error.strerror}", file=sys.stderr)
        return 1
    except UnicodeDecodeError:
        print(f"error: {args.file} is not UTF-8 text", file=sys.stderr)
        return 1
    stats = analyse(text, top=args.top)
    if args.json:
        print(json.dumps(stats, indent=2, ensure_ascii=False))
    else:
        print(format_report(stats, name=name))
    if args.chart:
        save_chart(stats["top_words"], args.chart, title=f"Most common words in {name}")
        print(f"chart saved to {args.chart}", file=sys.stderr)  # status message: keeps stdout clean
    return 0


if __name__ == "__main__":
    sys.exit(main())
