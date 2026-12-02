#!/usr/bin/env python3
"""Regenerate the progress table and problem index in README.md.

Scans problems/<topic>/<difficulty>/<NNNN-slug>/ and rewrites the text between
the <!-- PROGRESS:START --> / <!-- PROGRESS:END --> and
<!-- INDEX:START --> / <!-- INDEX:END --> markers.

Run with --check to fail (exit 1) if README.md is out of date.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROBLEMS = ROOT / "problems"
README = ROOT / "README.md"
DIFFICULTIES = ("easy", "medium", "hard")
BADGE = {"easy": "🟢 Easy", "medium": "🟡 Medium", "hard": "🔴 Hard"}

TOPIC_NAMES = {
    "01-arrays-and-hashing": "Arrays & Hashing",
    "02-two-pointers": "Two Pointers",
    "03-sliding-window": "Sliding Window",
    "04-stack": "Stack",
    "05-binary-search": "Binary Search",
    "06-linked-list": "Linked List",
    "07-trees": "Trees",
    "08-tries": "Tries",
    "09-heap-priority-queue": "Heap / Priority Queue",
    "10-backtracking": "Backtracking",
    "11-graphs": "Graphs",
    "12-advanced-graphs": "Advanced Graphs",
    "13-1d-dynamic-programming": "1-D Dynamic Programming",
    "14-2d-dynamic-programming": "2-D Dynamic Programming",
    "15-greedy": "Greedy",
    "16-intervals": "Intervals",
    "17-math-and-geometry": "Math & Geometry",
    "18-bit-manipulation": "Bit Manipulation",
}


def collect():
    data = {}
    for topic in sorted(p for p in PROBLEMS.iterdir() if p.is_dir()):
        data[topic.name] = {}
        for diff in DIFFICULTIES:
            d = topic / diff
            probs = sorted(p for p in d.iterdir() if p.is_dir()) if d.exists() else []
            data[topic.name][diff] = probs
    return data


def title_of(folder: Path) -> str:
    readme = folder / "README.md"
    if readme.exists():
        first = readme.read_text().splitlines()[0]
        if first.startswith("# "):
            return first[2:].strip()
    num, _, slug = folder.name.partition("-")
    return f"{int(num)}. {slug.replace('-', ' ').title()}"


def progress_table(data) -> str:
    rows = ["| Topic | 🟢 Easy | 🟡 Medium | 🔴 Hard | Total |", "|---|:-:|:-:|:-:|:-:|"]
    totals = {d: 0 for d in DIFFICULTIES}
    for topic, diffs in data.items():
        counts = {d: len(diffs[d]) for d in DIFFICULTIES}
        for d in DIFFICULTIES:
            totals[d] += counts[d]
        name = TOPIC_NAMES.get(topic, topic)
        rows.append(f"| [{name}](problems/{topic}) | {counts['easy']} | {counts['medium']} | {counts['hard']} | {sum(counts.values())} |")
    rows.append(f"| **Total** | **{totals['easy']}** | **{totals['medium']}** | **{totals['hard']}** | **{sum(totals.values())}** |")
    return "\n".join(rows)


def index(data) -> str:
    out = []
    for topic, diffs in data.items():
        entries = [(p, d) for d in DIFFICULTIES for p in diffs[d]]
        if not entries:
            continue
        out.append(f"### {TOPIC_NAMES.get(topic, topic)}\n")
        out.append("| # | Problem | Difficulty | Solution |")
        out.append("|--:|---|---|---|")
        for p, d in sorted(entries, key=lambda e: e[0].name):
            rel = p.relative_to(ROOT).as_posix()
            num = int(p.name.split("-", 1)[0])
            name = title_of(p).split(". ", 1)[-1]
            out.append(f"| {num} | [{name}]({rel}) | {BADGE[d]} | [Rust]({rel}/solution.rs) |")
        out.append("")
    return "\n".join(out).strip() or "_No problems solved yet._"


def replace(text: str, tag: str, body: str) -> str:
    pattern = re.compile(rf"(<!-- {tag}:START -->)(.*?)(<!-- {tag}:END -->)", re.S)
    return pattern.sub(lambda m: f"{m.group(1)}\n{body}\n{m.group(3)}", text)


def main() -> None:
    data = collect()
    old = README.read_text()
    new = replace(replace(old, "PROGRESS", progress_table(data)), "INDEX", index(data))
    if "--check" in sys.argv:
        if new != old:
            sys.exit("README.md is out of date: run `python3 scripts/update_readme.py`")
        print("README.md is up to date")
        return
    README.write_text(new)
    print("README.md updated")


if __name__ == "__main__":
    main()
