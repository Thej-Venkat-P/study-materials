#!/usr/bin/env python3
"""Check links in lessons and READMEs.

    python tools/check_links.py                 # internal (relative) links only — fast, offline
    python tools/check_links.py --online        # also verify external links (cached for 30 days)
    python tools/check_links.py 08-dsa --online --refresh

External checks:
    arXiv      ID looked up via the arXiv API; the paper title is shown, and flagged
               if it shares no words with the link text (catches a wrong ID).
    LeetCode   problem slug looked up via LeetCode's public GraphQL endpoint
               (title, difficulty, premium flag).
    others     HTTP GET. 404/410 = BROKEN. 401/403/429/5xx/timeouts = UNVERIFIED
               (the site may block scripts; check those by hand).
Exit code 1 if any internal link or any external link is BROKEN (or an arXiv title mismatches).
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import sys
import time
import xml.etree.ElementTree as ET
from collections import defaultdict
from pathlib import Path
from urllib.parse import urlparse

sys.path.insert(0, str(Path(__file__).resolve().parent))
from lessonlib import REPO, extract_links, file_lock, is_external, is_internal, markdown_sources, rel, resolve_internal, text_of  # noqa: E402

CACHE = REPO / "tools" / ".cache" / "links.json"
MANUAL = REPO / "tools" / "verified_links.txt"  # bot-blocked URLs verified by hand


def manual_links() -> dict[str, str]:
    out: dict[str, str] = {}
    if MANUAL.exists():
        for line in MANUAL.read_text().splitlines():
            if line.strip() and not line.lstrip().startswith("#"):
                url, _, note = line.partition("#")
                out[url.strip()] = note.strip()
    return out
ARXIV_RE = re.compile(r"arxiv\.org/(?:abs|pdf|html)/(\d{4}\.\d{4,5})(?:v\d+)?", re.I)
LEETCODE_RE = re.compile(r"leetcode\.com/problems/([a-z0-9-]+)", re.I)
UA = "Mozilla/5.0 (compatible; study-materials-link-check/1.0)"
STOP = {"with", "from", "that", "this", "your", "into", "over", "using", "paper", "arxiv", "the", "and", "for"}
ARXIV_RETRY_WAITS = (0, 10, 30)  # seconds before each attempt of one arXiv API batch


def words(text: str) -> set[str]:
    """Significant words for the title check — pure numbers (e.g. arXiv IDs in link text) don't count."""
    return {w for w in re.findall(r"[a-z0-9]{4,}", text.lower()) if w not in STOP and not w.isdigit()}


def load_cache() -> dict:
    try:
        return json.loads(CACHE.read_text())
    except (OSError, ValueError):
        return {}


def save_cache(cache: dict) -> None:
    """Merge our results into the cache on disk (another run may have saved meanwhile) and
    replace the file atomically."""
    CACHE.parent.mkdir(parents=True, exist_ok=True)
    with file_lock(CACHE):
        merged = load_cache()
        for key, entry in cache.items():
            if key not in merged or entry.get("checked", "") >= merged[key].get("checked", ""):
                merged[key] = entry
        tmp = CACHE.with_suffix(".tmp")
        tmp.write_text(json.dumps(merged, indent=1, sort_keys=True))
        tmp.replace(CACHE)


class Checker:
    def __init__(self, refresh: bool, max_age_days: int) -> None:
        import requests  # imported lazily so the offline mode has no network dependency

        self.requests = requests
        self.session = requests.Session()
        self.session.headers["User-Agent"] = UA
        self.cache = load_cache()
        self.refresh = refresh
        self.max_age = dt.timedelta(days=max_age_days)
        self.last_hit: dict[str, float] = {}

    def _fresh(self, key: str) -> dict | None:
        hit = self.cache.get(key)
        if not hit or self.refresh:
            return None
        if hit.get("status") == "UNVERIFIED" and key.startswith(("arxiv:", "leetcode:")):
            return None  # an API error or timeout is transient: ask again instead of reusing it for 30 days
        if dt.datetime.now() - dt.datetime.fromisoformat(hit["checked"]) > self.max_age:
            return None
        return hit

    def _store(self, key: str, status: str, detail: str) -> dict:
        self.cache[key] = {"status": status, "detail": detail, "checked": dt.datetime.now().isoformat(timespec="seconds")}
        return self.cache[key]

    def _polite(self, host: str, gap: float = 1.0) -> None:
        wait = self.last_hit.get(host, 0) + gap - time.monotonic()
        if wait > 0:
            time.sleep(wait)
        self.last_hit[host] = time.monotonic()

    def arxiv(self, ids: list[str]) -> None:
        todo = [i for i in ids if not self._fresh(f"arxiv:{i}")]
        for start in range(0, len(todo), 40):
            batch = todo[start:start + 40]
            r, error = None, None
            for wait in ARXIV_RETRY_WAITS:  # the API throttles with 403/429/503 now and then: back off and retry
                if wait:
                    time.sleep(wait)
                self._polite("export.arxiv.org", 3.0)
                try:
                    r = self.session.get(
                        "https://export.arxiv.org/api/query",
                        params={"id_list": ",".join(batch), "max_results": len(batch)},
                        timeout=60,  # the API sometimes takes 15–30 s for one batch
                    )
                    r.raise_for_status()
                    error = None
                    break
                except Exception as exc:  # noqa: BLE001
                    error = exc
            if error is not None:
                for i in batch:
                    self._store(f"arxiv:{i}", "UNVERIFIED", f"arXiv API error: {error}")
                continue
            ns = {"a": "http://www.w3.org/2005/Atom"}
            found = {}
            for entry in ET.fromstring(r.text).findall("a:entry", ns):
                eid = (entry.findtext("a:id", default="", namespaces=ns) or "").rsplit("/", 1)[-1]
                title = " ".join((entry.findtext("a:title", default="", namespaces=ns) or "").split())
                m = re.match(r"(\d{4}\.\d{4,5})", eid)
                if m and title and title.lower() != "error":
                    found[m.group(1)] = title
            for i in batch:
                if i in found:
                    self._store(f"arxiv:{i}", "OK", found[i])
                else:
                    self._store(f"arxiv:{i}", "BROKEN", "no such arXiv ID")

    def leetcode(self, slug: str) -> dict:
        key = f"leetcode:{slug}"
        if hit := self._fresh(key):
            return hit
        self._polite("leetcode.com", 1.0)
        query = "query q($s: String!) { question(titleSlug: $s) { title difficulty isPaidOnly } }"
        try:
            r = self.session.post(
                "https://leetcode.com/graphql",
                json={"query": query, "variables": {"s": slug}},
                headers={"Referer": f"https://leetcode.com/problems/{slug}/", "Content-Type": "application/json"},
                timeout=20,
            )
            if r.status_code != 200:
                return self._store(key, "UNVERIFIED", f"LeetCode API HTTP {r.status_code}")
            q = (r.json().get("data") or {}).get("question")
        except Exception as exc:  # noqa: BLE001
            return self._store(key, "UNVERIFIED", f"LeetCode API error: {exc}")
        if not q:
            return self._store(key, "BROKEN", "no such LeetCode problem")
        paid = " · premium" if q.get("isPaidOnly") else ""
        return self._store(key, "OK", f"{q['title']} · {q['difficulty']}{paid}")

    def http(self, url: str) -> dict:
        key = f"url:{url}"
        if hit := self._fresh(key):
            return hit
        self._polite(urlparse(url).netloc)
        try:
            r = self.session.get(url, timeout=20, allow_redirects=True, stream=True)
            code = r.status_code
            r.close()
        except Exception as exc:  # noqa: BLE001
            return self._store(key, "UNVERIFIED", f"{type(exc).__name__}")
        if code < 400:
            return self._store(key, "OK", f"HTTP {code}")
        if code in (404, 410):
            return self._store(key, "BROKEN", f"HTTP {code}")
        return self._store(key, "UNVERIFIED", f"HTTP {code}")


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("paths", nargs="*", help="files or folders (default: whole repo, minus legacy/local folders)")
    ap.add_argument("--online", action="store_true", help="verify external links too")
    ap.add_argument("--refresh", action="store_true", help="ignore cached results")
    ap.add_argument("--max-age", type=int, default=30, help="days a cached result stays valid")
    ap.add_argument("-v", "--verbose", action="store_true", help="list every external link with its result")
    args = ap.parse_args(argv)

    sources = markdown_sources(args.paths or None)
    internal_broken: list[str] = []
    external: dict[str, list[tuple[str, str]]] = defaultdict(list)  # url -> [(file, link text)]
    for src in sources:
        for label, target in extract_links(text_of(src)):
            if is_external(target):
                external[target].append((rel(src), label))
            elif is_internal(target) and not resolve_internal(src, target).exists():
                internal_broken.append(f"{rel(src)} → {target}")

    print(f"scanned {len(sources)} files: {sum(len(v) for v in external.values())} external links "
          f"({len(external)} unique), internal broken: {len(internal_broken)}")
    for line in internal_broken:
        print(f"  BROKEN internal  {line}")
    problems = len(internal_broken)
    if not args.online:
        print("(external links not checked — add --online)")
        return 1 if problems else 0

    chk = Checker(args.refresh, args.max_age)
    manual = manual_links()
    arxiv_ids = sorted({m.group(1) for u in external if (m := ARXIV_RE.search(u))})
    chk.arxiv(arxiv_ids)
    counts: dict[str, int] = defaultdict(int)
    for url in sorted(external):
        if m := ARXIV_RE.search(url):
            res = chk.cache[f"arxiv:{m.group(1)}"]
            if res["status"] == "OK":
                labels = " ".join(lbl for _f, lbl in external[url])
                if len(words(labels)) >= 2 and not (words(labels) & words(res["detail"])):
                    res = {**res, "status": "MISMATCH", "detail": f"title is '{res['detail']}' but link text says '{labels[:80]}'"}
        elif m := LEETCODE_RE.search(url):
            res = chk.leetcode(m.group(1).lower())
        else:
            res = chk.http(url)
        if res["status"] == "UNVERIFIED" and url in manual:
            res = {"status": "OK-MANUAL", "detail": manual[url]}
        counts[res["status"]] += 1
        if res["status"] != "OK" or args.verbose:
            where = ", ".join(sorted({f for f, _ in external[url]}))[:120]
            print(f"  {res['status']:10s} {url}\n             {res['detail']}  ← {where}")
        if res["status"] in ("BROKEN", "MISMATCH"):
            problems += 1
    save_cache(chk.cache)
    print("external: " + ", ".join(f"{k}={v}" for k, v in sorted(counts.items())))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
