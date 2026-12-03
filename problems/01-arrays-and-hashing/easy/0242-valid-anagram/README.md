# 242. Valid Anagram

**Topic:** Arrays & Hashing · **Difficulty:** Easy ·
[LeetCode](https://leetcode.com/problems/valid-anagram/) · [NeetCode](https://neetcode.io/problems/is-anagram/question)

## Problem

Given two strings `s` and `t`, return `true` if `t` uses exactly the same letters as
`s`, each the same number of times, in any order.

## My approach

The idea is simple. The property of an anagram is that two strings are anagrams of
each other if they have the same length and each letter has the same frequency. So
sorting each candidate must produce equal results; otherwise the candidates are not
anagrams.

## Complexity

|       | My answer | Correct | Why |
|-------|-----------|---------|-----|
| Time  | O(n log n), merge sort, since I sorted both candidates | O(n log n + m log m) | Correct: sorting dominates. Rust's stable `sort` is a merge-sort-based hybrid. |
| Space | Constant: I always use 2 new arrays, of size at most max(len(n), len(m)) | O(n + m) | The size bound is right (O(n + m) is the same as O(max(n, m))), but it is not constant: the arrays grow with the input. |

## Code analysis

- `s.chars().collect()` copies the string into a `Vec<char>` (4 bytes per `char`),
  because a `String` can't be sorted in place by characters.
- `chars_s.sort()` puts equal letters next to each other in a canonical order. It is a
  stable sort and may allocate a temporary buffer.
- `into_iter().collect::<String>()` builds a second allocation from the sorted
  characters. It isn't needed for the comparison.
- The same three steps are repeated for `t`.
- `sorted_s == sorted_t` is true only if both have the same characters with the same
  counts, so different lengths are covered too, but only after both have been sorted.

## Rust review

**Date:** 2026-12-03 · **Score:** 6/10

| Category       | Score | Why |
|----------------|:-----:|-----|
| Correctness    | 3/3   | All tests pass, including empty strings, different lengths and non-ASCII text. |
| Complexity     | 1/2   | O(n log n) time and O(n) space; with lowercase English letters, O(n) time and O(1) space is possible. |
| Idiomatic Rust | 1/3   | Needless re-collect into `String` (twice), `sort` where `sort_unstable` fits, explicit `return`. |
| Readability    | 1/2   | Clear names, but the same block is written twice. |

### Improvement points

1. Count letter frequencies in a `[i32; 26]` instead of sorting: O(n) time, O(1) space (relies on lowercase English input).
2. Return early when the lengths differ, before doing any work.
3. Compare the sorted `Vec<char>`s directly; building two `String`s adds allocations for nothing.
4. Use `sort_unstable` for `char`s, and move the repeated block into a helper that takes `&str`.
5. Drop the explicit `return` on the last expression.

### Rust concept to study

**Strings as bytes vs. chars.** `bytes()` yields `u8` values that can index a
fixed-size array (`b - b'a'`), while `chars()` decodes Unicode scalar values. Knowing
which one the input constraints allow is what makes the O(1) space solution possible.
[The Book, ch. 8.2](https://doc.rust-lang.org/book/ch08-02-strings.html)

## Notes

- Frequency array (lowercase English only): O(n + m) time, O(1) space.
- `HashMap<char, i32>` of counts (any Unicode): O(n + m) average time, O(k) space for
  `k` distinct characters.
- Sorting (this solution): O(n log n + m log m) time, O(n + m) space.
- Space lesson: "constant" is about how memory grows, not how many containers there
  are. Two arrays whose size follows the input are O(n + m).
