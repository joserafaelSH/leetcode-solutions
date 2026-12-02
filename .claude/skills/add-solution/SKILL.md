---
name: add-solution
description: Send a solved LeetCode/NeetCode problem to the GitHub repo. Gets the user's accepted Rust solution, asks them to explain the idea and the time/space complexity, runs the rust-review skill on it, writes the problem README with the analysis, review and Rust study topic, then commits and pushes. Use when the user says they solved a problem, pastes a solution, or asks to add, save, upload or send a solution to GitHub.
---

# Add a solution (full pipeline)

Run these steps in order. Don't skip any, and don't push before step 7.

```
1. Get solution → 2. Ask idea + complexity → 3. File + test
→ 4. Rust review → 5. Write README → 6. Update index → 7. Commit + push
```

The point of this repo is learning, not archiving. The user explains their solution
**in their own words before you comment on it**. The accepted code is filed exactly
as submitted. Improvements go in the README, not into the code.

## 1. Get the solution

Use the first source that works:

1. **Pasted in chat:** use it as-is.
2. **Browser:** if browser tools are available and the user has a NeetCode/LeetCode tab
   open, read the code from the editor or from the accepted submission (take a screenshot
   and zoom if the editor text can't be extracted). Also read the problem statement
   and the examples.
3. **Otherwise:** ask for the code and the problem name.

Work out these details. Ask only for what you can't determine:

| Field | Example |
|---|---|
| LeetCode number | 217 |
| Title (LeetCode's, not NeetCode's) | Contains Duplicate |
| Topic folder (table at the bottom) | `01-arrays-and-hashing` |
| Difficulty | easy / medium / hard |
| Examples | input → output |
| Links | LeetCode URL, NeetCode URL if known |

## 2. Ask about the idea and the complexity

Before giving any opinion, ask in one message (use AskUserQuestion or plain text):

1. **The idea:** what's the key insight, and why does it work?
2. **Time complexity**, and what `n` (and any other variable) means.
3. **Space complexity**: extra memory, not counting the input.

Wait for the answer. Don't hint at it. Keep their answer word for word; step 5 needs it.

## 3. File the code and test it

```bash
python3 scripts/new.py <topic> <difficulty> <number> "<Title>"
```

If the folder already exists, ask whether to replace the solution or add
`solution_2.rs`.

Fill in `solution.rs`:
- Header: number, title, links, `// Time:` and `// Space:` (fill these in after step 4).
- The user's code **unchanged, comments included**, inside `impl Solution`. Only add
  what's needed to compile it standalone: `use` lines (LeetCode imports
  `std::collections` implicitly) and `pub struct Solution;`. Tell the user about
  anything else you had to change.
- Tests: one `#[test]` per example, plus 1–2 edge cases (empty input, single element,
  negatives, duplicates, overflow, as relevant).

Run `./scripts/test.sh <problem folder>`. If a test you wrote is wrong, fix the test.
If the solution fails, tell the user and continue. The review in step 4 will apply the
correctness cap.

## 4. Rust review

Read `.claude/skills/rust-review/SKILL.md` and follow its steps 2–4 on this solution
(you already have the code and the test results). Show the user the full review in
chat: the score table, what's good, the improvement points with snippets, and the Rust
concept to study.

Also check the user's step-2 answers against the code:
- **Correct:** confirm in one line what drives the cost.
- **Partly correct or wrong:** say which part is off and point to the line that causes
  it. Give the correct value. Watch for average vs. worst-case hashing, amortized
  `Vec::push`, hidden `clone()`/sort costs, and recursion stack space.

Then put the **correct** complexity into the `// Time:` / `// Space:` header of
`solution.rs`.

Don't change the solution code. If the user asks to apply some improvements now, add
them as `solution_improved.rs` with the same tests and run them. The accepted
submission stays as it was.

## 5. Write the problem README

Fill in `README.md` (created from `template/README.md`) with everything collected:

- **Problem:** one or two sentences in your own words, not copied from LeetCode.
- **My approach:** the user's step-2 explanation, tidied for grammar but in their voice.
- **Complexity:** the table with *their answer*, the *correct value*, and one line on
  why. If they got it right, say so.
- **Code analysis:** walk through the solution in 3–6 bullets, covering what each key
  line or construct does and why it's there (e.g. "`seen.insert(n)` returns `false` on
  a duplicate, so `.all()` stops at the first repeat").
- **Rust review:** the date (YYYY-MM-DD), the score `X/10`, and the category table from
  step 4.
- **Improvement points:** numbered, one or two lines each, no code snippets.
- **Rust concept to study:** the concept from the review, a short explanation of why it
  matters for this code, and one link to the official docs (doc.rust-lang.org /
  the Rust Book) if you know the exact page.
- **Notes:** alternative approaches with their complexity, plus any analysis mistake
  phrased as a lesson.

## 6. Update the index

```bash
python3 scripts/update_readme.py
./scripts/test.sh <problem folder>
```

## 7. Commit and push

Invoking this skill is the user's request to publish, so no extra confirmation is
needed, unless something unexpected shows up in `git status` (files outside this
problem's folder other than `README.md`). In that case, ask before including them.

```bash
git add problems/<topic>/<difficulty>/<folder> README.md
git commit -m "Add <number>. <Title> (<difficulty>, <topic name>) — review <X>/10"
git push
```

If the push fails because of authentication or because there's no remote, don't
retry with other methods. Tell the user the commit is ready locally and give them
the `git push` command to run.

Finish with one line: problem, folder, score, and a link to the file on GitHub
(`https://github.com/joserafaelSH/leetcode-solutions/tree/main/<path>`).

## Topic folders (NeetCode 150)

| NeetCode section | Folder |
|---|---|
| Arrays & Hashing | `01-arrays-and-hashing` |
| Two Pointers | `02-two-pointers` |
| Sliding Window | `03-sliding-window` |
| Stack | `04-stack` |
| Binary Search | `05-binary-search` |
| Linked List | `06-linked-list` |
| Trees | `07-trees` |
| Tries | `08-tries` |
| Heap / Priority Queue | `09-heap-priority-queue` |
| Backtracking | `10-backtracking` |
| Graphs | `11-graphs` |
| Advanced Graphs | `12-advanced-graphs` |
| 1-D Dynamic Programming | `13-1d-dynamic-programming` |
| 2-D Dynamic Programming | `14-2d-dynamic-programming` |
| Greedy | `15-greedy` |
| Intervals | `16-intervals` |
| Math & Geometry | `17-math-and-geometry` |
| Bit Manipulation | `18-bit-manipulation` |

If a problem isn't in NeetCode 150, use the topic LeetCode tags it with first, and tell
the user which folder you picked.
