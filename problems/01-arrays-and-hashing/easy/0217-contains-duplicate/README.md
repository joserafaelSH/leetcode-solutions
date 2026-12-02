# 217. Contains Duplicate

**Topic:** Arrays & Hashing · **Difficulty:** Easy ·
[LeetCode](https://leetcode.com/problems/contains-duplicate/) · [NeetCode](https://neetcode.io/problems/duplicate-integer/question)

## Problem

Given an integer array `nums`, return `true` if any value appears more than once, otherwise `false`.

## My approach

The idea is to do a count: if an element is counted more than once, it is a
duplicate, so return `true`. Otherwise return `false`.

## Complexity

|       | My answer | Correct | Why |
|-------|-----------|---------|-----|
| Time  | O(n), `n` is the input length; we loop over all elements at most once | O(n) average | Correct. One `insert` per element, each O(1) on average. |
| Space | O(n); in the worst case there are no repeated elements and the `HashSet` holds the whole input | O(n) | Correct. `with_capacity(nums.len())` also reserves room for `n` elements up front, even if a duplicate shows up early. |

## Code analysis

- `HashSet::with_capacity(nums.len())` stores only the values (no map values needed)
  and allocates once, so the set never has to grow and rehash.
- `nums.into_iter()` consumes the vector and yields each `i32` by value. It only
  creates the iterator; nothing runs until `.all()` asks for elements.
- `seen.insert(n)` returns `true` for a new value and `false` for one already in the set.
- `.all(...)` is `true` only if every insert succeeds, and it stops at the first
  `false`, so the loop exits early on the first duplicate.
- The leading `!` turns "all values are new" into "there is a duplicate".

## Rust review

**Date:** 2026-12-02 · **Score:** 9/10

| Category       | Score | Why |
|----------------|:-----:|-----|
| Correctness    | 3/3   | All tests pass, including empty, single element, negatives and `i32` extremes. |
| Complexity     | 2/2   | O(n) average time, O(n) space: the optimal time for this problem. |
| Idiomatic Rust | 3/3   | `HashSet`, pre-sized, owned input consumed, short-circuiting adapter. |
| Readability    | 1/2   | `!…all(insert)` is a double negation, and the comments describe mechanics, one inaccurately. |

### Improvement points

1. Use `.any(|n| !seen.insert(n))`: it reads directly as "is any value already seen?" and moves the negation next to what it negates.
2. Tighten the comments: `into_iter` is not a loop (it creates a lazy iterator that `.all()` drives), and the early exit is the thing worth noting.
3. *Optional:* `with_capacity` trades memory for speed. It avoids rehashing, but over-allocates when a duplicate appears early.

### Rust concept to study

**Iterator laziness and short-circuiting consumers** (`any`, `all`, `find`,
`position`). Adapters such as `into_iter` or `map` do no work by themselves; a
consumer pulls the elements and may stop early. That is why this one-liner is as
efficient as a `for` loop with an early `return`.
[Iterator::any](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.any) ·
[The Book, ch. 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html)

## Notes

- Brute force (compare every pair): O(n²) time, O(1) space.
- Sort, then compare neighbours: O(n log n) time, O(1) extra space with `sort_unstable`.
- Build the whole set and compare `set.len()` with `nums.len()`: O(n) time and space, but no early exit.
- Wording lesson: the solution doesn't count occurrences, it only tracks presence.
  That is exactly why a `HashSet` is enough and a `HashMap` of counts isn't needed.
- Hashing is O(1) on average; with pathological collisions the worst case is O(n²).
