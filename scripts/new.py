#!/usr/bin/env python3
"""Scaffold a new problem folder from the template.

Usage:
    python3 scripts/new.py <topic> <difficulty> <number> "<Title>"

Example:
    python3 scripts/new.py arrays easy 1 "Two Sum"
    -> problems/01-arrays-and-hashing/easy/0001-two-sum/

<topic> can be the folder name, its number ("01") or any unique part of it ("sliding").
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROBLEMS = ROOT / "problems"
TEMPLATE = ROOT / "template"
DIFFICULTIES = ("easy", "medium", "hard")


def find_topic(query: str) -> Path:
    topics = sorted(p for p in PROBLEMS.iterdir() if p.is_dir())
    q = query.lower()
    matches = [t for t in topics if t.name == q or t.name.startswith(q.zfill(2) + "-") or q in t.name]
    if len(matches) != 1:
        names = "\n  ".join(t.name for t in (matches or topics))
        sys.exit(f"Topic '{query}' matched {len(matches)} folders. Pick one of:\n  {names}")
    return matches[0]


def topic_label(folder: str) -> str:
    from update_readme import TOPIC_NAMES  # noqa: E402
    return TOPIC_NAMES.get(folder, folder)


def main() -> None:
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    topic_q, difficulty, number, title = sys.argv[1:]
    difficulty = difficulty.lower()
    if difficulty not in DIFFICULTIES:
        sys.exit(f"Difficulty must be one of {DIFFICULTIES}")

    topic = find_topic(topic_q)
    slug = re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
    folder = topic / difficulty / f"{int(number):04d}-{slug}"
    if folder.exists():
        sys.exit(f"{folder.relative_to(ROOT)} already exists")
    folder.mkdir(parents=True)

    sys.path.insert(0, str(Path(__file__).parent))
    values = {
        "{{NUMBER}}": str(int(number)),
        "{{TITLE}}": title,
        "{{SLUG}}": slug,
        "{{TOPIC}}": topic_label(topic.name),
        "{{DIFFICULTY}}": difficulty.capitalize(),
    }
    for name in ("solution.rs", "README.md"):
        text = (TEMPLATE / name).read_text()
        for k, v in values.items():
            text = text.replace(k, v)
        (folder / name).write_text(text)

    print(f"Created {folder.relative_to(ROOT)}/")
    subprocess.run([sys.executable, str(Path(__file__).parent / "update_readme.py")], check=True)


if __name__ == "__main__":
    main()
