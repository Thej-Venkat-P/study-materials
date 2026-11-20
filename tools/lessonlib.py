"""Shared helpers for the repo tools: find lessons, load their text, extract links and sections."""

from __future__ import annotations

import contextlib
import fcntl
import hashlib
import json
import re
from dataclasses import dataclass, field
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]

SKIP_DIRS = {
    ".git", ".venv", "_legacy", "node_modules", "target", ".ipynb_checkpoints",
    "__pycache__", ".cache", ".pytest_cache", ".ruff_cache",
}
TRACK_RE = re.compile(r"^\d\d-[a-z0-9-]+$")
LESSON_RE = re.compile(r"^(?:\d\d|A\d+)_[a-z0-9_]+\.(?:ipynb|md)$")

FENCED_RE = re.compile(r"^[ \t]*```.*?^[ \t]*```[^\n]*$", re.S | re.M)
INLINE_CODE_RE = re.compile(r"`[^`\n]*`")
HTML_COMMENT_RE = re.compile(r"<!--.*?-->", re.S)
LINK_RE = re.compile(r"(!?)\[([^\]]*)\]\(\s*<?((?:[^()\s>]|\([^()\s>]*\))+)>?(?:\s+(?:\"[^\"]*\"|'[^']*'))?\s*\)")  # one level of balanced parentheses in the target, e.g. Wikipedia titles
AUTOLINK_RE = re.compile(r"<(https?://[^>\s]+)>")
HREF_RE = re.compile(r"""(?:href|src)\s*=\s*["']([^"']+)["']""")
MERMAID_RE = re.compile(r"^[ \t]*```mermaid[ \t]*$", re.M)
FENCE_LINE_RE = re.compile(r"^[ \t]*```", re.M)
HEADING_RE = re.compile(r"^(#{1,6})[ \t]+(.*?)[ \t]*#*[ \t]*$", re.M)
LEVEL_RE = re.compile(r"Level:\s*\**\s*(Core|Stretch)", re.I)
UPDATED_RE = re.compile(r"(?:updated|as of|last verified):?\s*\**\s*(\d{4}-\d{2}-\d{2})", re.I)
SOLUTION_RE = re.compile(r"<details>\s*<summary>[^<]*solution[^<]*</summary>", re.I)  # interview "Answer" blocks don't count
WAIVE_RE = re.compile(r"<!--\s*waive:\s*([a-z_]+)", re.I)
EXERCISE_HEAD_RE = re.compile(r"^#{2,4}[ \t]+(?:Exercise|Task)\b", re.M | re.I)


def is_companion_lab(path: Path) -> bool:
    """True for ``NN_topic_lab.ipynb`` when a lesson with the same number sits beside it (the lab belongs to
    that lesson). A ``_lab`` notebook without such a sibling is a lesson in its own right."""
    m = re.match(r"(\d+)_", path.name)
    if not path.stem.endswith("_lab") or not m:
        return path.stem.endswith("_lab")
    return any(p != path and p.suffix in (".md", ".ipynb") and not p.stem.endswith("_lab")
               for p in path.parent.glob(f"{m.group(1)}_*"))


def strip_code(md: str) -> str:
    """Remove fenced code blocks, inline code and HTML comments (they shouldn't count as prose or links)."""
    md = FENCED_RE.sub("", md)
    md = HTML_COMMENT_RE.sub("", md)
    return INLINE_CODE_RE.sub("", md)


def extract_links(md: str, *, include_images: bool = True) -> list[tuple[str, str]]:
    """Return (text, target) pairs for markdown links, autolinks and href/src attributes outside code."""
    text = FENCED_RE.sub("", md)
    text = INLINE_CODE_RE.sub("", text)
    out: list[tuple[str, str]] = []
    for bang, label, target in LINK_RE.findall(text):
        if bang and not include_images:
            continue
        out.append((label, target))
    out += [("", u) for u in AUTOLINK_RE.findall(text)]
    out += [("", u) for u in HREF_RE.findall(text)]
    return out


def is_external(target: str) -> bool:
    return target.startswith(("http://", "https://"))


def is_internal(target: str) -> bool:
    return not re.match(r"^[a-z][a-z0-9+.-]*:", target, re.I) and not target.startswith("#")


def resolve_internal(source: Path, target: str, root: Path = REPO) -> Path:
    clean = target.split("#", 1)[0].split("?", 1)[0]
    if clean.startswith("/"):
        return (root / clean.lstrip("/")).resolve()
    return (source.parent / clean).resolve()


def headings(md: str) -> list[tuple[int, str, int, int]]:
    """(level, title, start, end-of-heading-line) for headings outside code blocks."""
    clean = strip_code(md)
    return [(len(m.group(1)), m.group(2), m.start(), m.end()) for m in HEADING_RE.finditer(clean)]


def has_heading(md: str, name: str) -> bool:
    name = name.lower().replace("’", "'")
    return any(name in t.lower().replace("’", "'") for _, t, _, _ in headings(md))


def section(md: str, name: str) -> str | None:
    """Text under the first heading (level >= 2) containing ``name``, up to the next same/higher heading."""
    clean = strip_code(md)
    heads = [(len(m.group(1)), m.group(2), m.start(), m.end()) for m in HEADING_RE.finditer(clean)]
    for i, (level, title, _start, end) in enumerate(heads):
        if level >= 2 and name.lower() in title.lower():
            stop = len(clean)
            for level2, _t, start2, _e in heads[i + 1:]:
                if level2 <= level:
                    stop = start2
                    break
            return clean[end:stop]
    return None


@dataclass
class Lesson:
    path: Path
    kind: str  # "ipynb" | "md"
    markdown: str
    code_cells: list[str] = field(default_factory=list)
    code_blocks: int = 0  # fenced, non-mermaid code blocks inside markdown
    image_outputs: int = 0  # rendered images in notebook outputs
    executed: bool = False

    @property
    def level(self) -> str | None:
        m = LEVEL_RE.search(self.markdown[:4000])
        return m.group(1).title() if m else None

    @property
    def updated(self) -> str | None:
        m = UPDATED_RE.search(self.markdown)
        return m.group(1) if m else None

    @property
    def mermaid(self) -> int:
        return len(MERMAID_RE.findall(self.markdown))

    @property
    def md_images(self) -> int:
        return sum(1 for bang, _l, _t in LINK_RE.findall(strip_code(self.markdown)) if bang)

    @property
    def words(self) -> int:
        return len(strip_code(self.markdown).split())

    @property
    def waivers(self) -> set[str]:
        return {w.lower() for w in WAIVE_RE.findall(self.markdown)}


def load_lesson(path: Path) -> Lesson:
    path = Path(path)
    if path.suffix == ".ipynb":
        nb = json.loads(path.read_text(encoding="utf-8"))
        md_parts: list[str] = []
        code: list[str] = []
        images = 0
        executed = True
        for cell in nb.get("cells", []):
            src = cell.get("source", "")
            src = "".join(src) if isinstance(src, list) else src
            if cell.get("cell_type") == "markdown":
                md_parts.append(src)
            elif cell.get("cell_type") == "code":
                code.append(src)
                if src.strip() and cell.get("execution_count") is None:
                    executed = False
                for out in cell.get("outputs", []):
                    data = out.get("data", {})
                    if "image/png" in data or "image/svg+xml" in data:
                        images += 1
        return Lesson(path, "ipynb", "\n\n".join(md_parts), code, 0, images, executed and any(c.strip() for c in code))
    text = path.read_text(encoding="utf-8")
    fences = len(FENCE_LINE_RE.findall(text)) // 2
    mermaid = len(MERMAID_RE.findall(text))
    return Lesson(path, "md", text, [], max(0, fences - mermaid), 0, True)


def is_lesson_file(p: Path) -> bool:
    if p.name == "README.md":
        return False
    if LESSON_RE.match(p.name):
        return True
    return p.suffix == ".md" and p.parent.name == "10-frontier"


def skipped(p: Path, root: Path = REPO) -> bool:
    try:
        parts = p.resolve().relative_to(root.resolve()).parts
    except ValueError:
        parts = p.parts
    if any(x in SKIP_DIRS or x.startswith(".x-") for x in parts[:-1]):
        return True
    return bool(parts) and parts[0] in {"tools", "datasets", "docker"}


def track_dirs(root: Path = REPO) -> list[Path]:
    return sorted(p for p in root.iterdir() if p.is_dir() and TRACK_RE.match(p.name))


def find_lessons(targets: list[str | Path] | None = None, root: Path = REPO) -> list[Path]:
    """Lesson files under the given files/dirs (default: every track folder)."""
    paths = [Path(t) for t in targets] if targets else track_dirs(root)
    found: set[Path] = set()
    for t in paths:
        t = t if t.is_absolute() else (Path.cwd() / t)
        if t.is_file():
            if is_lesson_file(t):
                found.add(t.resolve())
        elif t.is_dir():
            for p in t.rglob("*"):
                if p.is_file() and is_lesson_file(p) and not skipped(p, root):
                    found.add(p.resolve())
    return sorted(found)


def markdown_sources(targets: list[str | Path] | None = None, root: Path = REPO) -> list[Path]:
    """All .md and .ipynb files to scan for links (skips legacy, local .x-* folders, templates, builds)."""
    paths = [Path(t) for t in targets] if targets else [root]
    found: set[Path] = set()
    for t in paths:
        t = t if t.is_absolute() else (Path.cwd() / t)
        candidates = [t] if t.is_file() else list(t.rglob("*"))
        for p in candidates:
            if p.suffix not in (".md", ".ipynb") or not p.is_file():
                continue
            try:
                parts = p.resolve().relative_to(root.resolve()).parts
            except ValueError:
                parts = p.parts
            if any(x in SKIP_DIRS or x.startswith(".x-") for x in parts[:-1]):
                continue
            if parts[:2] == ("tools", "templates"):
                continue
            found.add(p.resolve())
    return sorted(found)


def text_of(path: Path) -> str:
    """Markdown text of a .md file or the markdown cells of a notebook."""
    if path.suffix == ".ipynb":
        return load_lesson(path).markdown
    return path.read_text(encoding="utf-8")


def rel(p: Path, root: Path = REPO) -> str:
    try:
        return str(p.resolve().relative_to(root.resolve()))
    except ValueError:
        return str(p)


@contextlib.contextmanager
def file_lock(path: Path):
    """Hold an exclusive lock while reading-modifying-writing a shared file.

    Several authors (people or agents) may ship lessons at the same time; track READMEs, the
    link cache and plan checklists are shared, so their updates are serialised with this lock.
    The lock is a separate file under tools/.cache/locks, so the target itself is never touched.
    """
    lock_dir = REPO / "tools" / ".cache" / "locks"
    lock_dir.mkdir(parents=True, exist_ok=True)
    name = hashlib.sha1(str(Path(path).resolve()).encode()).hexdigest()[:16] + ".lock"
    with open(lock_dir / name, "w") as handle:
        fcntl.flock(handle, fcntl.LOCK_EX)
        try:
            yield
        finally:
            fcntl.flock(handle, fcntl.LOCK_UN)
