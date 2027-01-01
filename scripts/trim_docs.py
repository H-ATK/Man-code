#!/usr/bin/env python3
"""Rolling archive trimmer for auto-growing logs (D509).

Keeps active entry files bounded; moves older content verbatim into
docs/l9.5/archive/round-logs/ (evidence is never deleted).

Windows kept in the active files:
  * 设计文档/17-路线图、里程碑与验收.md and 规划清单/Man三环Gate清单.md:
      latest 20 round bullets (`- Bxx-Ryy（...`).  Older bullets -> archive.
  * 设计文档/21-实测记录（第5轮）.md:
      latest 10 `## N.` sections (new rounds are appended by b29). Older -> archive.
  * KNOWN_PITFALLS.md:
      latest 10 full `## P-n（...` blocks (newest first; b29 inserts new ones at the
      top before the current anchor). P-01..P-24 title summary and usage/footer are
      kept in place. Older P blocks -> archive.

Usage:
    python scripts/trim_docs.py           # apply trim (safe no-op when under window)
    python scripts/trim_docs.py --check   # report only; exit 1 if trim is needed
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ARCH = ROOT / "docs/l9.5/archive/round-logs"
BULLET_RE = re.compile(r"^- B\d+-R\d+（")
SEC_RE = re.compile(r"^## \d+\.")
P_RE = re.compile(r"^## P-(\d+)（")


def append_archive(name: str, title: str, source: str, blocks: list[str]) -> None:
    if not blocks:
        return
    ARCH.mkdir(parents=True, exist_ok=True)
    path = ARCH / name
    if not path.exists():
        path.write_text(f"# {title}\n\n> 来源：`{source}`；原样滚动归档（D509，证据不删）。新内容追加在末尾。\n\n", encoding="utf-8", newline="\n")
    with path.open("a", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(blocks).rstrip() + "\n\n")


def trim_bullets(rel: str, archive_name: str, title: str, keep: int = 20) -> tuple[bool, int, int]:
    p = ROOT / rel
    if not p.exists():
        return False, 0, 0
    before = p.stat().st_size
    lines = p.read_text(encoding="utf-8").splitlines()
    idx = [i for i, l in enumerate(lines) if BULLET_RE.match(l)]
    if len(idx) <= keep:
        return False, len(idx), before
    keep_idx = set(idx[-keep:])
    removed = [lines[i] for i in idx if i not in keep_idx]
    new_lines = [l for i, l in enumerate(lines) if i not in set(i for i in idx if i not in keep_idx)]
    append_archive(archive_name, title, rel, removed)
    p.write_text("\n".join(new_lines) + "\n", encoding="utf-8", newline="\n")
    return True, len(idx) - len(removed), before


def trim_21(keep: int = 10) -> tuple[bool, int, int]:
    rel = "设计文档/21-实测记录（第5轮）.md"
    p = ROOT / rel
    if not p.exists():
        return False, 0, 0
    before = p.stat().st_size
    lines = p.read_text(encoding="utf-8").splitlines()
    heads = [i for i, l in enumerate(lines) if SEC_RE.match(l)]
    if len(heads) <= keep:
        return False, len(heads), before
    cutoff = heads[-keep]
    # header: everything before the first section heading; avoid duplicating old sections
    header = lines[: heads[0]]
    kept = lines[cutoff:]
    removed = lines[heads[0]:cutoff]
    # strip trailing blank run from removed/kept joins nicely
    append_archive("21-sections.md", "21 实测记录滚动归档（旧 section 原文）", rel, removed)
    note = "> 滚动归档（D509）：只保留最近 10 个 `## N.` section；更早原文见 `docs/l9.5/archive/round-logs/21-sections.md`（默认不读，按需 grep）。"
    if not any("滚动归档（D509）" in l for l in header):
        # insert after the first blockquote group if possible, else at end of header
        header = header + ["", note]
    new = "\n".join(header + kept).rstrip() + "\n"
    p.write_text(new, encoding="utf-8", newline="\n")
    return True, keep, before


def trim_kp(keep: int = 10) -> tuple[bool, int, int]:
    rel = "KNOWN_PITFALLS.md"
    p = ROOT / rel
    if not p.exists():
        return False, 0, 0
    before = p.stat().st_size
    lines = p.read_text(encoding="utf-8").splitlines()
    p_heads = [i for i, l in enumerate(lines) if P_RE.match(l)]
    if len(p_heads) <= keep:
        return False, len(p_heads), before
    usage = next((i for i, l in enumerate(lines) if l.startswith("## 使用方式")), len(lines))
    # P blocks live between first P heading and usage (usage/footer kept at end)
    block_heads = [h for h in p_heads if h < usage]
    # Build blocks: heading -> next heading (or usage); keep newest `keep` blocks.
    # Newest is assumed first (b29 inserts new P blocks at the top before the anchor).
    starts = block_heads
    removed = []
    keep_start = starts[keep] if len(starts) > keep else usage
    removed_start = starts[keep] if len(starts) > keep else usage
    # blocks from index keep..end are older and moved
    for j in range(keep, len(starts)):
        a = starts[j]
        b = starts[j + 1] if j + 1 < len(starts) else usage
        removed.append("\n".join(lines[a:b]).rstrip())
    new_lines = lines[: removed_start] + lines[usage:]
    # clean excessive blank lines at the cut
    while len(new_lines) > 1 and new_lines[-1].strip() == "":
        new_lines.pop()
    append_archive("known-pitfalls.md", "KNOWN_PITFALLS 滚动归档（旧 P 条目原文）", rel, removed)
    p.write_text("\n".join(new_lines) + "\n", encoding="utf-8", newline="\n")
    return True, keep, before


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true", help="report only, do not modify")
    args = ap.parse_args()

    tasks = [
        ("17", lambda: trim_bullets("设计文档/17-路线图、里程碑与验收.md", "17-rounds.md", "17 路线图历轮 bullet 滚动归档", 20)),
        ("Gate", lambda: trim_bullets("规划清单/Man三环Gate清单.md", "Gate-rounds.md", "Gate 清单历轮 bullet 滚动归档", 20)),
        ("21", lambda: trim_21(10)),
        ("KNOWN_PITFALLS", lambda: trim_kp(10)),
    ]

    if args.check:
        # Do not mutate on check: calculate by loading copies is overkill; report current window sizes only.
        print("trim_docs --check: run without --check to apply; window caps: bullets=20, 21 sections=10, P blocks=10")
        # simple check counts
        counts = {}
        for label, rel, pat in [
            ("17", "设计文档/17-路线图、里程碑与验收.md", BULLET_RE),
            ("Gate", "规划清单/Man三环Gate清单.md", BULLET_RE),
            ("21", "设计文档/21-实测记录（第5轮）.md", SEC_RE),
            ("KNOWN_PITFALLS", "KNOWN_PITFALLS.md", P_RE),
        ]:
            l = (ROOT / rel).read_text(encoding="utf-8", errors="ignore").splitlines() if (ROOT / rel).exists() else []
            counts[label] = sum(1 for x in l if pat.match(x))
        print("current counts:", counts)
        over = (counts["17"] > 20 or counts["Gate"] > 20 or counts["21"] > 10 or counts["KNOWN_PITFALLS"] > 10)
        print("trim needed:", over)
        return 1 if over else 0

    changed = False
    for label, fn in tasks:
        did, count, before = fn()
        after = {"17": ROOT / "设计文档/17-路线图、里程碑与验收.md", "Gate": ROOT / "规划清单/Man三环Gate清单.md"}.get(label)
        print(f"{label}: trimmed={did} kept={count} bytes_before={before}")
        changed = changed or did
    print("trim complete; changed=", changed)
    return 0


if __name__ == "__main__":
    sys.exit(main())
