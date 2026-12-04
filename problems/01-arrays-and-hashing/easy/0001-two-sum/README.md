# 1. Two Sum

**Topic:** Arrays & Hashing · **Difficulty:** Easy ·
[LeetCode](https://leetcode.com/problems/two-sum/) · [NeetCode](https://neetcode.io/problems/two-integer-sum/)

## Problem

Given an array of integers and a target, return the indices of two different elements
that add up to the target.

## My approach

The idea is to track the difference between the target and each value of the input
array, mapping `target - nums[i]` to `i`. If the current element exists in the hash
map, it means that `nums[map[current]] + nums[i] = target`.

## Complexity

|       | My answer | Correct | Why |
|-------|-----------|---------|-----|
| Time  | O(n), one loop through the input array | O(n) average | Correct: one `get` and at most one `insert` per element, each O(1) on average. |
| Space | O(n), the new hash map will have at most `len(input)` entries | O(n) | Correct: one entry per element visited before the match. |

## Code analysis

- `HashMap<i32, i32>` maps a *wanted* value to the index of the element that needs it.
- `nums.iter().enumerate()` yields each index with its value; `&n` copies the `i32` out.
- `h.get(&n)` asks whether an earlier element was waiting for `n`. If so, `[j, i]` is
  returned with `j < i`.
- `h.insert(target - n, i as i32)` runs after the lookup, so an element can never pair
  with itself.
- `let mut i = 0;` is never used: the loop's `i` shadows it.
- `vec![]` covers the case with no pair, which the problem guarantees won't happen.

## Rust review

**Date:** 2026-12-04 · **Score:** 8/10

| Category       | Score | Why |
|----------------|:-----:|-----|
| Correctness    | 3/3   | All tests pass, including duplicates, negatives and no pair. |
| Complexity     | 2/2   | O(n) average time, O(n) space: the optimal time for this problem. |
| Idiomatic Rust | 2/3   | Good `enumerate` and `if let`; unused `mut` variable (compiler warnings), map not pre-sized. |
| Readability    | 1/2   | Dead line, and `h` doesn't say what the map holds. |

### Improvement points

1. Delete `let mut i = 0;`. It is dead code and causes two compiler warnings.
2. Rename `h` to something like `wanted`, since its keys are the values still needed.
3. *Optional:* use `HashMap::with_capacity(nums.len())` to avoid rehashing; the explicit type annotation can then go too.

### Rust concept to study

**Shadowing and compiler warnings.** The `i` in the `for` pattern is a new binding
that hides the outer `i`, so the outer one is never read. Rust reports this; reading
the warnings (or running Clippy) catches it before submitting.
[The Book, ch. 3.1](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html#shadowing)

## Notes

- Brute force (every pair): O(n²) time, O(1) space.
- Sort values with their indices, then two pointers: O(n log n) time, O(n) space.
- The mirror variant stores `value -> index` and looks up `target - n`; same complexity.
- `target - n` fits in `i32` under the problem's constraints. For arbitrary input,
  `checked_sub` would avoid an overflow.
- Hashing is O(1) on average; the theoretical worst case is O(n²) time.
