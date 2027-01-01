#!/usr/bin/env python3
"""Check the lessons of 14-cloud-and-deployment by doing what the reader does.

    python tools/check_cloud.py 14-cloud-and-deployment/02-containers/03_data.md   # one lesson, commands included
    python tools/check_cloud.py                                                    # all lessons, one after the other
    python tools/check_cloud.py --static [lesson.md …]                             # files and rules only, no Docker

Every lesson has a key: the letter of its section and its number, for example c03. Its files are in
labs/c03_<topic>/. The commands of a lesson run in a copy of this folder, in the same safe shell that
`./lab start c03` opens: made-up AWS keys, an empty home folder, an own file for Kubernetes clusters.

    ```bash         runs, in the order of the lesson, in one shell; every command must succeed
    ```bash fails   runs, and its last command must fail
    ```bash skip    doesn't run (a real account, or something that needs a person)
    ```text         must appear in the output of the ```bash block before it ("..." skips lines, "…" skips
                    a part of a line; times, sizes, dates, IDs and addresses may differ)
    ```text sample  not checked
    ```yaml, ```dockerfile, ```python, ```hcl …   each part must appear in a file of the lab ("sketch": not checked)
    ```console      not checked

Rules that protect the reader: no `aws` (only `awslab`), no boto3 without `import labguard`, no AWS
provider without made-up keys, no `sudo`, no command that deletes other people's containers, no image
without a version. At the end nothing with the name lab-<key> may be left in Docker.
Exit code 1 if any step fails.
"""

from __future__ import annotations

import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TRACK = ROOT / "14-cloud-and-deployment"
LABS = TRACK / "labs"
LETTERS = {
    "01-foundations": "f", "02-containers": "c", "03-ci-cd": "d", "04-aws-core": "a", "05-serverless-and-events": "s",
    "06-infrastructure-as-code": "i", "07-kubernetes": "k", "08-operations-and-ai": "o", "09-projects": "p",
}
FENCE_RE = re.compile(r"^( *)```(\w+)([^\n]*)\n(.*?)^ *```[ \t]*$", re.S | re.M)
SKIP_LINE_RE = re.compile(r"^(?:(?:#|//|--)\s*)?(?:\.\.\.|…)$")
WORDS = {"bash": {"", "fails", "skip"}, "text": {"", "sample"}}          # other languages: "" or "sketch"
FREE = {"console", "mermaid", "markdown"}
BLOCK_SECONDS = 300

# What changes from run to run, in the lesson and in the output: replaced by the same word on both sides.
CHANGING = [(re.compile(p), r) for p, r in [
    (r"\x1b\[[0-9;]*[A-Za-z]", ""),
    (r"\d{4}-\d\d-\d\d(?:[T ]\d\d:\d\d(?::\d\d(?:[.,]\d+)?)?(?:Z|[+-]\d\d:?\d\d)?)?", "<date>"),
    (r"\b\d\d:\d\d:\d\d(?:[.,]\d+)?\b", "<date>"),
    (r"\b(?:sha256:)?[0-9a-f]{12,}\b", "<id>"),
    (r"(?<=-)[0-9a-z]{8,10}-[0-9a-z]{5}\b", "<pod>"),
    (r"\b(?:10|172|192)(?:\.\d{1,3}){3}\b", "<ip>"),
    (r"\b\d+(?:\.\d+)?\s?(?:[KMGT]i?B|kB|B|bytes)\b", "<size>"),
    (r"\b(?:\d+h)?(?:\d+m)?\d+(?:\.\d+)?\s?(?:ms|µs|us|s|sec|seconds?|minutes?|hours?)\b", "<time>"),
    (r"\babout an? (?:minute|hour)\b", "<time>"),
]]

RULES = [(re.compile(p, re.M), why) for p, why in [
    (r"^\s*(?:\S+=\S*\s+)*aws\s", "use `awslab`: plain `aws` would reach the reader's real account"),
    (r"^\s*sudo\s", "no sudo on the reader's computer (inside a lab server it's fine: ssh … sudo …)"),
    (r"docker (?:system|volume|container|image|network|builder) prune", "prune deletes things of other projects"),
    (r"docker (?:rm|stop|kill)[^\n]*\$\(docker ps", "deletes or stops containers of other projects"),
    (r"^\s*(?:curl|wget)[^\n|]*\|\s*(?:sudo\s+)?(?:ba)?sh\b", "never run a downloaded script unread"),
]]


def report(step: str, ok: bool, details: str = "") -> bool:
    print(f"{'PASS' if ok else 'FAIL'}  {step}", flush=True)
    if not ok and details.strip():
        print("\n".join("      " + line for line in details.strip().splitlines()[-40:]))
    return ok


# ---------------------------------------------------------------- the lesson text

def blocks(lesson: str) -> list[tuple[int, str, str, str]]:
    """(line, language, word, content) of every code block; blocks inside lists lose their indentation."""
    out = []
    for m in FENCE_RE.finditer(lesson):
        body = re.sub(rf"^{m[1]}", "", m[4], flags=re.M) if m[1] else m[4]
        out.append((lesson.count("\n", 0, m.start()) + 1, m[2].lower(), m[3].strip(), body))
    return out


def normal(text: str) -> list[str]:
    """Lines without repeated spaces and blank lines, and with changing parts replaced."""
    for pattern, word in CHANGING:
        text = pattern.sub(word, text)
    return [" ".join(line.split()) for line in text.splitlines() if line.strip()]


def parts(lines: list[str]) -> list[list[str]]:
    """The lines cut where one says only "..."."""
    out: list[list[str]] = [[]]
    for line in lines:
        if SKIP_LINE_RE.match(line):
            out.append([])
        else:
            out[-1].append(line)
    return [p for p in out if p]


def same(shown: str, real: str) -> bool:
    return shown == real or ("…" in shown and re.fullmatch(".*".join(map(re.escape, shown.split("…"))), real) is not None)


def contains(haystack: list[str], needle: list[str]) -> bool:
    n = len(needle)
    return any(all(map(same, needle, haystack[i:i + n])) for i in range(len(haystack) - n + 1))


def missing_parts(shown: str, real: list[list[str]]) -> list[str]:
    return [p[0][:90] for p in parts(normal(shown)) if not any(contains(text, p) for text in real)]


def rule_problems(text: str, where: str, first_line: int = 1) -> list[str]:
    return [f"{where}:{first_line + text.count(chr(10), 0, m.start() + len(m[0]) - len(m[0].lstrip()))}: {why}"
            for pattern, why in RULES for m in pattern.finditer(text)]


def file_problems(path: Path) -> list[str]:
    """Rules for one file of a lab."""
    text, name, found = path.read_text(encoding="utf-8", errors="replace"), path.name, []
    if path.suffix == ".sh":
        found += rule_problems(text, name)
    if path.suffix == ".py" and "boto3" in text and not re.search(r"^import labguard", text, re.M):
        found.append(f"{name}: boto3 without `import labguard`")
    if path.suffix == ".tf" and re.search(r'^provider "aws"', text, re.M) and not re.search(r'access_key\s*=\s*"test"', text):
        found.append(f'{name}: the AWS provider needs access_key = "test", secret_key = "test"')
    if path.suffix in (".yaml", ".yml", ".tf") or name.startswith("Dockerfile"):
        stages = set(re.findall(r"^FROM .* [Aa][Ss] (\S+)", text, re.M))
        for image in re.findall(r"""^(?:FROM(?: --platform=\S+)?|\s*-?\s*image:)\s+["']?([^\s"']+)""", text, re.M):
            last = image.rsplit("/", 1)[-1]
            if image in stages or image == "scratch" or "$" in image or "{" in image:
                continue
            if "@sha256:" not in image and (":" not in last or last.endswith(":latest")):
                found.append(f"{name}: image without a version: {image}")
    return found


def text_problems(lesson: str, lab: Path | None) -> list[str]:
    """Static part: known words behind the fences, file excerpts, rules for commands."""
    files = [f for f in sorted(lab.rglob("*")) if f.is_file() and f.stat().st_size < 1_000_000] if lab else []
    texts = [normal(f.read_text(encoding="utf-8", errors="replace")) for f in files]
    problems = []
    for line, language, word, body in blocks(lesson):
        allowed = WORDS.get(language, {"", "sketch"})
        if language in FREE:
            continue
        if word not in allowed:
            problems.append(f"line {line}: ```{language} {word}: allowed here: {sorted(allowed)}")
        elif language == "bash" and word != "skip":
            problems += rule_problems(body, "line", line + 1)
        elif language not in WORDS and not word:
            problems += [f"line {line}: ```{language} block not found in a file of the lab: {p}" for p in missing_parts(body, texts)]
    for f in files:
        problems += file_problems(f)
    return problems


# ---------------------------------------------------------------- running a lesson

def key_of(lesson: Path) -> str:
    """c03 for 14-cloud-and-deployment/02-containers/03_topic.md."""
    return LETTERS[lesson.parent.name] + lesson.name[:2]


def lab_of(key: str) -> Path | None:
    return next((p for p in sorted(LABS.glob(f"{key}_*")) if p.is_dir()), None)


def docker(*args: str) -> str:
    return subprocess.run(["docker", *args], capture_output=True, text=True, timeout=120).stdout.strip()


def left_over(key: str) -> list[str]:
    """Containers, networks and volumes of this lab that still exist."""
    names = [("container", docker("ps", "-a", "--format", "{{.Names}}"))]
    names += [(kind, docker(kind, "ls", "--format", "{{.Name}}")) for kind in ("network", "volume")]
    return [f"{kind} {n}" for kind, text in names for n in text.split() if re.match(rf"lab-{key}(?:[-_]|$)", n)]


def environment(home: Path, key: str) -> dict[str, str]:
    """The reader's shell with an empty home folder: no login, no key and no cluster of this computer is visible."""
    keep = {k: v for k, v in os.environ.items() if k in ("PATH", "LANG", "TERM", "TZ", "LAB_CLUSTER")}
    config = home / ".docker"
    config.mkdir()
    plugins = [str(p) for p in (Path.home() / ".docker/cli-plugins", Path("/usr/lib/docker/cli-plugins"), Path("/usr/local/lib/docker/cli-plugins")) if p.exists()]
    (config / "config.json").write_text('{"cliPluginsExtraDirs": [%s]}' % ", ".join(f'"{p}"' for p in plugins))
    return keep | {"HOME": str(home), "LAB": key, "LABS": str(LABS), "DOCKER_HOST": docker("context", "inspect", "--format", "{{.Endpoints.docker.Host}}"),
                   "DOCKER_CLI_HINTS": "false", "BUILDKIT_PROGRESS": "plain"}


def run_blocks(key: str, lab: Path | None, commands: list[tuple[str, str]]) -> list[tuple[int, str, str]]:
    """Run (word, content) one after the other in one shell → (exit code, failed commands, output) for each."""
    with tempfile.TemporaryDirectory(prefix=f"check_cloud_{key}_") as tmp:
        base = Path(tmp)
        home, work, log = base / "home", base / "home" / "cloud-labs" / key, base / "log"
        home.mkdir(), log.mkdir(), work.parent.mkdir()
        shutil.copytree(lab, work) if lab else work.mkdir()
        script = ['source "$LABS/shared/env.sh"', f'cd "{work}"', "set -E"]
        for n, (_word, body) in enumerate(commands):
            (log / f"{n}.sh").write_text(body)
            script += [f"trap 'echo \"$BASH_COMMAND\" >> \"{log}/{n}.failed\"' ERR", f'source "{log}/{n}.sh" > "{log}/{n}.out" 2>&1 < /dev/null',
                       f'echo $? > "{log}/{n}.code"']
        proc = subprocess.Popen(["bash", "-c", "\n".join(script)], env=environment(home, key), cwd=home, start_new_session=True,
                                stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
        results: list[tuple[int, str, str]] = []
        for n in range(len(commands)):
            end, code = time.monotonic() + BLOCK_SECONDS, log / f"{n}.code"
            while not code.exists() and proc.poll() is None and time.monotonic() < end:
                time.sleep(0.05)
            time.sleep(0.02)
            out, failed = log / f"{n}.out", log / f"{n}.failed"
            done = code.exists() and code.read_text().strip()
            results.append((int(done) if done else -1, failed.read_text() if failed.exists() else "", out.read_text(errors="replace") if out.exists() else ""))
            if not done:
                break
        try:
            os.killpg(proc.pid, signal.SIGTERM)          # programs that a lesson left running in the background
        except ProcessLookupError:
            pass
        proc.wait(timeout=10)
        return results


def run_lesson(lesson: Path, verbose: bool = False) -> list[bool]:
    key = key_of(lesson)
    lab, all_blocks = lab_of(key), blocks(lesson.read_text(encoding="utf-8"))
    commands = [(line, word, body) for line, language, word, body in all_blocks if language == "bash" and word != "skip"]
    if not commands:
        return []
    started, problems = time.monotonic(), []
    try:
        results = run_blocks(key, lab, [(word, body) for _l, word, body in commands])
        remains = left_over(key)
    finally:
        subprocess.run([str(LABS / "lab"), "clean", key], capture_output=True, env=os.environ | {"LAB_HOME": tempfile.gettempdir() + "/check_cloud_none"})
    output_of: dict[int, str] = {}
    for (line, word, body), (code, failed, out) in zip(commands, results):
        output_of[line] = out
        if verbose:
            print(f"--- line {line}, exit code {code}\n{out.rstrip()}")
        if code == -1:
            problems.append(f"line {line}: no end after {BLOCK_SECONDS} s, or the shell ended:\n{out[-1500:]}")
        elif word == "fails" and code == 0:
            problems.append(f"line {line}: this block should fail, but it succeeds")
        elif word != "fails" and (code or failed):
            problems.append(f"line {line}: failed: {failed.strip() or body.strip().splitlines()[-1]}\n{out[-1500:]}")
    results_ok = [report(f"{key}: {len(results)} of {len(commands)} blocks run ({time.monotonic() - started:.0f} s)", not problems and len(results) == len(commands), "\n".join(problems))]
    shown, last = [], None
    for line, language, word, body in all_blocks:
        if language == "bash":
            last = line if word != "skip" else None
        elif language == "text" and not word:
            if last not in output_of:
                shown.append(f"line {line}: ```text without a ```bash block that was run before it")
            else:
                shown += [f"line {line}: not in the output of the commands above: {p}" for p in missing_parts(body, [normal(output_of[last])])]
    results_ok.append(report(f"{key}: output shown in the lesson", not shown, "\n".join(shown)))
    results_ok.append(report(f"{key}: nothing is left in Docker", not remains, "\n".join(remains) + "\n(the lesson needs a last step that cleans up; removed now)"))
    return results_ok


def tool_checks(folders: list[Path]) -> list[bool]:
    """Programs that read the files of the labs: shellcheck, docker, actionlint, tofu. A missing one is skipped."""
    files = [f for d in folders for f in d.rglob("*") if f.is_file() and ".terraform" not in f.parts]
    jobs = [("shellcheck", ["shellcheck"], [f for f in files if f.suffix == ".sh" or f.parent.name == "bin" or f.name == "lab"]),
            ("actionlint", ["actionlint"], [f for f in files if "workflows" in f.parts and f.suffix in (".yml", ".yaml")]),
            ("tofu", ["tofu", "fmt", "-check", "-diff"], [f for f in files if f.suffix == ".tf"])]
    results = []
    for name, command, chosen in jobs:
        if chosen and shutil.which(name):
            proc = subprocess.run([*command, *map(str, chosen)], capture_output=True, text=True)
            results.append(report(f"{name} ({len(chosen)} files)", proc.returncode == 0, proc.stdout + proc.stderr))
        elif chosen:
            print(f"skip  {name} (not installed)")
    return results


def lessons() -> list[Path]:
    return sorted(p for s in LETTERS for p in (TRACK / s).glob("[0-9][0-9]_*.md"))


def main(argv: list[str]) -> int:
    static, verbose = "--static" in argv, "-v" in argv
    chosen = [Path(a).resolve() for a in argv if not a.startswith("-")]
    todo = chosen or lessons()
    folders = [LABS / "shared", *filter(None, (lab_of(key_of(p)) for p in todo))] if chosen else [LABS]
    results = tool_checks(folders)
    for lesson in todo:
        problems = text_problems(lesson.read_text(encoding="utf-8"), lab_of(key_of(lesson)))
        results.append(report(f"{key_of(lesson)}: rules, and files shown in the lesson", not problems, "\n".join(problems)))
    if not static:
        if not docker("version", "--format", "{{.Server.Version}}"):
            print("FAIL  Docker isn't running (use --static for the checks that don't need it)")
            return 1
        for lesson in todo:
            results += run_lesson(lesson, verbose)
    failed = results.count(False)
    print(f"\n{len(results)} steps: {len(results) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
