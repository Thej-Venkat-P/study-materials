"""Tests for text_analyzer.py. Every test that touches a file uses pytest's ``tmp_path`` folder."""

import json

import pytest

import text_analyzer as ta

TEXT = """Notes from the meeting

The meeting started late. Was it worth it? Yes! Mail ana@example.org or see
https://example.org/notes.

Ana's notes: the plan, the budget and the plan again.
"""

# ── words, sentences, patterns ─────────────────────────────────────────────────────────


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("Don't panic: it's 9 o'clock!", ["don't", "panic", "it's", "o'clock"]),
        ("Café CRÈME, déjà vu", ["café", "crème", "déjà", "vu"]),
        ("snake_case and 42 numbers--dashes", ["snake", "case", "and", "numbers", "dashes"]),
        ("", []),
    ],
)
def test_tokenize(text, expected):
    assert ta.tokenize(text) == expected


def test_emails_and_urls_are_found_once_each_without_trailing_punctuation():
    text = "Write to a.b@x.example.com, or a.b@x.example.com. See https://x.example.com/p?q=1."
    assert ta.find_emails(text) == ["a.b@x.example.com"]
    assert ta.find_urls(text) == ["https://x.example.com/p?q=1"]


def test_strip_patterns_keeps_their_parts_out_of_the_word_count():
    words = ta.tokenize(ta.strip_patterns(TEXT))
    assert "org" not in words and "https" not in words and "ana" not in words
    assert "ana's" in words


def test_sentences_end_at_punctuation_and_paragraph_breaks():
    assert ta.split_sentences(TEXT) == [
        "Notes from the meeting",
        "The meeting started late.",
        "Was it worth it?",
        "Yes!",
        "Mail ana@example.org or see https://example.org/notes.",
        "Ana's notes: the plan, the budget and the plan again.",
    ]


def test_an_abbreviation_is_a_known_limitation():
    assert len(ta.split_sentences("Dr. Rao arrived. She left.")) == 3  # "Dr." ends a "sentence"


def test_top_words_skips_stopwords_and_keeps_first_seen_order_for_ties():
    words = ta.tokenize("the plan and the budget and the plan")
    assert ta.top_words(words, 5) == [("plan", 2), ("budget", 1)]
    assert ta.top_words(words, 1, stopwords=frozenset()) == [("the", 3)]


# ── the summary ────────────────────────────────────────────────────────────────────────


def test_analyse_counts():
    stats = ta.analyse(TEXT, top=2)
    assert (stats["sentences"], stats["paragraphs"]) == (6, 3)
    assert stats["top_words"] == [("notes", 2), ("meeting", 2)]  # ties: first seen first
    assert stats["emails"] == ["ana@example.org"]
    assert stats["urls"] == ["https://example.org/notes"]


def test_analyse_empty_text_has_no_division_by_zero():
    stats = ta.analyse("")
    assert stats["words"] == stats["sentences"] == 0
    assert stats["avg_word_length"] == stats["avg_sentence_length"] == 0.0


def test_read_text_normalises_line_endings_apostrophes_and_bom(tmp_path):
    path = tmp_path / "win.txt"
    path.write_bytes("﻿It’s fine.\r\nNext line.\r\n".encode("utf-8"))
    assert ta.read_text(path) == "It's fine.\nNext line.\n"


# ── command line ───────────────────────────────────────────────────────────────────────


@pytest.fixture
def notes(tmp_path):
    path = tmp_path / "notes.txt"
    path.write_text(TEXT, encoding="utf-8")
    return path


def test_main_prints_a_report(notes, capsys):
    assert ta.main([str(notes), "--top", "3"]) == 0
    out = capsys.readouterr().out
    assert out.startswith("Report for notes.txt\n")
    assert "Top 3 words" in out and "E-mail addresses (1): ana@example.org" in out


def test_main_json_output_is_valid_json(notes, capsys):
    assert ta.main([str(notes), "--json"]) == 0
    stats = json.loads(capsys.readouterr().out)
    assert stats["top_words"][0] == ["notes", 2]  # JSON has no tuples: pairs come back as lists


def test_main_saves_a_png_chart(notes, tmp_path, capsys):
    chart = tmp_path / "top.png"
    assert ta.main([str(notes), "--chart", str(chart)]) == 0
    assert chart.read_bytes()[:8] == b"\x89PNG\r\n\x1a\n"  # the signature every PNG file starts with
    assert "chart saved" in capsys.readouterr().err


def test_main_reports_a_missing_file_with_exit_code_1(tmp_path, capsys):
    assert ta.main([str(tmp_path / "missing.txt")]) == 1
    assert "No such file or directory" in capsys.readouterr().err


def test_main_reports_a_non_utf8_file_with_exit_code_1(tmp_path, capsys):
    path = tmp_path / "latin1.txt"
    path.write_bytes("café".encode("latin-1"))
    assert ta.main([str(path)]) == 1
    assert "not UTF-8 text" in capsys.readouterr().err


@pytest.mark.parametrize("top", ["0", "-3", "many"])
def test_top_must_be_a_positive_integer(notes, top):
    with pytest.raises(SystemExit) as info:
        ta.build_parser().parse_args([str(notes), "--top", top])
    assert info.value.code == 2
