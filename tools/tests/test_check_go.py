"""Tests for the comparison of Go lessons with their code and output (no Go toolchain needed)."""

from pathlib import Path

import check_go
import check_lessons
import lessonlib

SOURCE = """package main

func main() {
\ts := []int{1, 2, 3}   // three values
\tt := append(s, 4)
\tfmt.Println(len(t), cap(t))
}
"""
OUTPUT = "== 1. append ==\n  4 6\n\n== 2. copy ==\n  [1 2 3]\n"


def block(language: str, body: str, info: str = "") -> str:
    return f"Text.\n\n```{language}{info}\n{body}\n```\n"


def problems(md: str) -> list[str]:
    return check_go.unverified_blocks(md, [SOURCE], OUTPUT)


def test_excerpts_match_whatever_their_indentation_and_alignment():
    assert problems(block("go", "s := []int{1, 2, 3} // three values\nt := append(s, 4)")) == []
    assert problems(block("text", "== 1. append ==\n4 6")) == []


def test_changed_code_or_output_is_reported_with_its_line():
    found = problems(block("go", "t := append(s, 5)") + block("text", "4 8"))
    assert len(found) == 2 and found[0].startswith("line 3:") and "output" in found[1]


def test_skipped_lines_split_a_block_into_parts():
    assert problems(block("go", "func main() {\n// ...\nfmt.Println(len(t), cap(t))")) == []
    assert problems(block("text", "4 6\n...\n[1 2 3]")) == []
    assert problems(block("go", "func main() {\nfmt.Println(len(t), cap(t))")) != []


def test_unchecked_blocks_and_unknown_words():
    assert problems(block("go", "does not compile", " sketch") + block("text", "12 ms", " sample")) == []
    assert problems(block("console", "$ go vet")) == []
    assert "only word allowed" in problems(block("go", "x := 1", " wrong"))[0]


def test_prefix_and_profile():
    lesson = Path("13-go/02-intermediate/03_goroutines_and_channels.md")
    assert check_go.prefix_of(lesson) == "i03"
    made = lessonlib.Lesson(lesson, "md", "Level: Stretch")
    assert check_lessons.profile_of(made) == "go-stretch"
