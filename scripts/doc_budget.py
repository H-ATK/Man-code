#!/usr/bin/env python3
"""Document budget / anti-bloat guard (D509).

Checks the token-lean entry files and rolling logs so they cannot silently grow
back into megabytes. Exits non-zero on hard-cap failure so round/close scripts
can refuse to commit until trim/archive has run.

Usage:
    python scripts/doc_budget.py            # main repo (language) budgets
    python scripts/doc_budget.py --all      # also check the other 9 repos' entry docs
    python scripts/doc_budget.py --quiet    # only failures/warnings

Policy: docs/l9.5/doc-growth-policy.md ; decisions: 19 D508/D509.
Hard rules:
  * detail belongs in round reports / ledger; entry files carry current state + pointers
  * 17/Gate keep last 20 round bullets; 21 keep last 10 sections; KNOWN_PITFALLS keeps
    P-01..P-24 summary + last 10 P blocks (automated trim in b29 round tools)
  * archive files are evidence and are not counted as active reading surface
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SIBLINGS = ROOT.parent

MAIN_CAPS = [
    # (relative path, hard cap bytes, warn-at bytes)
    ("AGENTS.md", 14_336, 10_240),
    ("HANDOFF.md", 8_192, 4_096),
    ("status/manifest.json", 30_720, 10_240),
    ("KNOWN_PITFALLS.md", 40_000, 30_000),
    ("设计文档/21-实测记录（第5轮）.md", 20_000, 12_000),
    ("设计文档/17-路线图、里程碑与验收.md", 250_000, 220_000),
    ("规划清单/Man三环Gate清单.md", 250_000, 220_000),
    ("设计文档/README.md", 15_000, 14_000),
    ("设计文档/AI-INDEX.md", 6_144, 5_000),
    ("设计文档/19-当前有效决策速查.md", 8_192, 7_000),
]

# Other repos: entry docs + total active markdown (excluding archives/evidence).
OTHER_REPOS = [
    "Man编辑器开发",
    "Pure系统开发",
    "Man应用ui库",
    "pure系统ui库",
    "embedded系统ui库",
    "驱动核心库",
    "通用驱动库",
    "iso驱动库",
    "embedded驱动库",
]
OTHER_ENTRY_CAPS = {
    "AGENTS.md": (14_336, 12_000),
    "README.md": (12_000, 10_000),
    "AI-INDEX.md": (4_096, 3_500),
}
OTHER_ACTIVE_MD_CAPS = {
    "Man编辑器开发": (1_400_000, 1_250_000),
    "Pure系统开发": (600_000, 550_000),
    "Man应用ui库": (80_000, 70_000),
    "pure系统ui库": (20_000, 16_000),
    "embedded系统ui库": (90_000, 80_000),
    "驱动核心库": (60_000, 52_000),
    "通用驱动库": (35_000, 30_000),
    "iso驱动库": (50_000, 44_000),
    "embedded驱动库": (25_000, 22_000),
}


def size(p: Path) -> int:
    return p.stat().st_size if p.exists() else -1


def fmt(n: int) -> str:
    if n < 0:
        return "MISSING"
    if n >= 1024 * 1024:
        return f"{n/1048576:.2f}MB"
    if n >= 1024:
        return f"{n/1024:.1f}KB"
    return f"{n}B"


def active_md_bytes(repo: Path) -> int:
    total = 0
    for f in repo.rglob("*.md"):
        parts = set(f.parts)
        if ".git" in parts or "target" in parts or "node_modules" in parts:
            continue
        if "archive" in parts:
            continue
        total += f.stat().st_size
    return total


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--all", action="store_true", help="also check the other 9 repos")
    ap.add_argument("--quiet", action="store_true")
    args = ap.parse_args()

    fails: list[str] = []
    warns: list[str] = []

    def emit(line: str) -> None:
        if not args.quiet:
            print(line)

    emit("== main repo: document budget (D509) ==")
    for rel, hard, warn in MAIN_CAPS:
        n = size(ROOT / rel)
        if n < 0:
            fails.append(f"missing {rel}")
            emit(f"FAIL  {rel}: MISSING (cap {fmt(hard)})")
            continue
        status = "OVER" if n > hard else ("WARN" if n > warn else "ok")
        if n > hard:
            fails.append(f"{rel} {n} > {hard}")
        elif n > warn:
            warns.append(f"{rel} {n} > warn {warn}")
        emit(f"{status:4s}  {rel}: {fmt(n)} / cap {fmt(hard)} (warn {fmt(warn)})")

    # Anchor / structure invariants (protect b29 automation)
    inv = []
    agents = (ROOT / "AGENTS.md").read_text(encoding="utf-8", errors="ignore") if (ROOT / "AGENTS.md").exists() else ""
    handoff = (ROOT / "HANDOFF.md").read_text(encoding="utf-8", errors="ignore") if (ROOT / "HANDOFF.md").exists() else ""
    kp = (ROOT / "KNOWN_PITFALLS.md").read_text(encoding="utf-8", errors="ignore") if (ROOT / "KNOWN_PITFALLS.md").exists() else ""
    p17 = (ROOT / "设计文档/17-路线图、里程碑与验收.md")
    gate = (ROOT / "规划清单/Man三环Gate清单.md")
    t17 = p17.read_text(encoding="utf-8", errors="ignore") if p17.exists() else ""
    tgate = gate.read_text(encoding="utf-8", errors="ignore") if gate.exists() else ""
    inv.append(("AGENTS takeover line", bool(re.search(r"^> \*\*▶ (?:接管|主线接回)（B\d\d R\d+", agents, re.M))))
    inv.append(("HANDOFF marker", "# HANDOFF —" in handoff and "- 最新：" in handoff))
    inv.append(("KNOWN_PITFALLS P anchor", bool(re.search(r"^## P-\d+", kp, re.M))))
    inv.append(("17 latest round bullet", bool(re.search(r"^- B\d+-R\d+（", t17, re.M))))
    inv.append(("Gate latest round bullet", bool(re.search(r"^- B\d+-R\d+（", tgate, re.M))))
    for name, ok in inv:
        if not ok:
            fails.append(f"invariant: {name}")
        emit(f"{'ok' if ok else 'FAIL':4s}  invariant: {name}")

    try:
        m = json.loads((ROOT / "status/manifest.json").read_text(encoding="utf-8"))
        # If a current cycle is active, require it in manifest; avoid hard-coding the cycle.
        state = m.get("state", "")
        emit(f"      manifest keys={len(m)} state={str(state)[:80]}")
    except Exception as e:  # pragma: no cover
        fails.append(f"manifest parse: {e}")
        emit(f"FAIL  manifest parse: {e}")

    if args.all:
        emit("\n== other repos: entry + active markdown budgets ==")
        for repo_name in OTHER_REPOS:
            repo = SIBLINGS / repo_name
            if not repo.exists():
                warns.append(f"{repo_name} missing")
                emit(f"WARN  {repo_name}: directory missing")
                continue
            for rel, (hard, warn) in OTHER_ENTRY_CAPS.items():
                n = size(repo / rel)
                if n < 0:
                    if rel == "AI-INDEX.md":
                        emits = f"WARN  {repo_name}/{rel}: MISSING (recommended)"
                        emit(emits)
                        warns.append(f"{repo_name}/{rel} missing")
                    else:
                        fails.append(f"{repo_name}/{rel} missing")
                        emit(f"FAIL  {repo_name}/{rel}: MISSING")
                    continue
                st = "OVER" if n > hard else ("WARN" if n > warn else "ok")
                if n > hard:
                    fails.append(f"{repo_name}/{rel} {n} > {hard}")
                elif n > warn:
                    warns.append(f"{repo_name}/{rel} {n} > warn {warn}")
                emit(f"{st:4s}  {repo_name}/{rel}: {fmt(n)} / cap {fmt(hard)}")
            active = active_md_bytes(repo)
            hard, warn = OTHER_ACTIVE_MD_CAPS.get(repo_name, (10_000_000, 8_000_000))
            st = "OVER" if active > hard else ("WARN" if active > warn else "ok")
            if active > hard:
                fails.append(f"{repo_name} active md {active} > {hard}")
            elif active > warn:
                warns.append(f"{repo_name} active md {active} > warn {warn}")
            emit(f"{st:4s}  {repo_name} active md: {fmt(active)} / cap {fmt(hard)}")

    emit("\n== summary ==")
    emit(f"failures={len(fails)} warnings={len(warns)}")
    for f in fails:
        print("FAIL:", f)
    if not args.quiet:
        for w in warns:
            print("WARN:", w)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
