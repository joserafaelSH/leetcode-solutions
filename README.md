# 🦀 LeetCode / NeetCode Solutions in Rust

![Language](https://img.shields.io/badge/language-Rust-orange?logo=rust)
![Roadmap](https://img.shields.io/badge/roadmap-NeetCode%20150-blue)

My solutions to [LeetCode](https://leetcode.com) problems, following the
[NeetCode 150](https://neetcode.io/practice) roadmap. Every problem is organized
by **topic** and **difficulty**, and comes with:

- a Rust solution with explanatory comments and its time/space complexity,
- unit tests built from the problem's examples and edge cases,
- a short write-up of the approach and the alternatives.

## 📊 Progress

<!-- PROGRESS:START -->
| Topic | 🟢 Easy | 🟡 Medium | 🔴 Hard | Total |
|---|:-:|:-:|:-:|:-:|
| [Arrays & Hashing](problems/01-arrays-and-hashing) | 3 | 1 | 0 | 4 |
| [Two Pointers](problems/02-two-pointers) | 0 | 0 | 0 | 0 |
| [Sliding Window](problems/03-sliding-window) | 0 | 0 | 0 | 0 |
| [Stack](problems/04-stack) | 0 | 0 | 0 | 0 |
| [Binary Search](problems/05-binary-search) | 0 | 0 | 0 | 0 |
| [Linked List](problems/06-linked-list) | 0 | 0 | 0 | 0 |
| [Trees](problems/07-trees) | 0 | 0 | 0 | 0 |
| [Tries](problems/08-tries) | 0 | 0 | 0 | 0 |
| [Heap / Priority Queue](problems/09-heap-priority-queue) | 0 | 0 | 0 | 0 |
| [Backtracking](problems/10-backtracking) | 0 | 0 | 0 | 0 |
| [Graphs](problems/11-graphs) | 0 | 0 | 0 | 0 |
| [Advanced Graphs](problems/12-advanced-graphs) | 0 | 0 | 0 | 0 |
| [1-D Dynamic Programming](problems/13-1d-dynamic-programming) | 0 | 0 | 0 | 0 |
| [2-D Dynamic Programming](problems/14-2d-dynamic-programming) | 0 | 0 | 0 | 0 |
| [Greedy](problems/15-greedy) | 0 | 0 | 0 | 0 |
| [Intervals](problems/16-intervals) | 0 | 0 | 0 | 0 |
| [Math & Geometry](problems/17-math-and-geometry) | 0 | 0 | 0 | 0 |
| [Bit Manipulation](problems/18-bit-manipulation) | 0 | 0 | 0 | 0 |
| **Total** | **3** | **1** | **0** | **4** |
<!-- PROGRESS:END -->

## 📁 Repository structure

```
problems/
├── 01-arrays-and-hashing/
│   ├── easy/
│   │   └── 0217-contains-duplicate/
│   │       ├── README.md      # problem, approach, complexity
│   │       └── solution.rs    # solution + unit tests
│   ├── medium/
│   └── hard/
├── 02-two-pointers/
│   └── ...
└── 18-bit-manipulation/
scripts/                       # helper scripts (scaffold, index, tests)
template/                      # template for new problems
```

Topic folders are numbered in the order of the NeetCode roadmap: Arrays & Hashing →
Two Pointers → Sliding Window → Stack → Binary Search → Linked List → Trees → Tries →
Heap / Priority Queue → Backtracking → Graphs → Advanced Graphs → 1-D DP → 2-D DP →
Greedy → Intervals → Math & Geometry → Bit Manipulation.

Problem folders are named `<LeetCode number>-<slug>` (zero-padded so they sort correctly).

## 🧩 Solutions

<!-- INDEX:START -->
### Arrays & Hashing

| # | Problem | Difficulty | Solution |
|--:|---|---|---|
| 1 | [Two Sum](problems/01-arrays-and-hashing/easy/0001-two-sum) | 🟢 Easy | [Rust](problems/01-arrays-and-hashing/easy/0001-two-sum/solution.rs) |
| 49 | [Group Anagrams](problems/01-arrays-and-hashing/medium/0049-group-anagrams) | 🟡 Medium | [Rust](problems/01-arrays-and-hashing/medium/0049-group-anagrams/solution.rs) |
| 217 | [Contains Duplicate](problems/01-arrays-and-hashing/easy/0217-contains-duplicate) | 🟢 Easy | [Rust](problems/01-arrays-and-hashing/easy/0217-contains-duplicate/solution.rs) |
| 242 | [Valid Anagram](problems/01-arrays-and-hashing/easy/0242-valid-anagram) | 🟢 Easy | [Rust](problems/01-arrays-and-hashing/easy/0242-valid-anagram/solution.rs) |
<!-- INDEX:END -->

## 🛠️ Workflow

**Add a new problem**

```bash
python3 scripts/new.py <topic> <difficulty> <number> "<Title>"

# example
python3 scripts/new.py two-pointers easy 125 "Valid Palindrome"
```

This creates the folder from the template and refreshes the tables in this README.
Paste your accepted solution into `solution.rs`, add tests, fill in the write-up.

**Or with Claude Code (recommended):** run `/add-solution`. This runs the full pipeline:

1. gets your accepted solution (pasted, or from your open NeetCode/LeetCode tab);
2. asks you to explain the idea and the time/space complexity;
3. files the code with tests;
4. runs a **Rust review** (score 0–10, improvement points, a Rust concept to study);
5. writes the problem's README with your approach, a code analysis and the review;
6. commits and pushes to GitHub.

To review any solution on its own, run `/rust-review`. Both skills live in `.claude/skills/`.

**Run the tests**

```bash
./scripts/test.sh                               # every problem
./scripts/test.sh problems/01-arrays-and-hashing  # one topic
```

Each `solution.rs` is a standalone file (no Cargo project needed) and is compiled
with `rustc --test`.

**Refresh the README tables** (after adding or moving problems by hand)

```bash
python3 scripts/update_readme.py
```

## 📚 Resources

- [NeetCode roadmap](https://neetcode.io/roadmap)
- [LeetCode problem set](https://leetcode.com/problemset/)
- [The Rust standard library](https://doc.rust-lang.org/std/)

---

Solutions are my own; problem statements belong to LeetCode.
