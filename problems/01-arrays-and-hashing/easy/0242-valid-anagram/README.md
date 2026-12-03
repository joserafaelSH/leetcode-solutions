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

---

# Solution 2: frequency count

[`solution_2.rs`](solution_2.rs)

## My approach

The idea is to count the frequency of each value using constant space, by creating an
array for the 26 characters. With `char - b'a'` we can normalize the ASCII values of
`a`–`z` into a 0–25 range. At the end, if any position has a non-zero value, the
strings are not anagrams.

## Complexity

|       | My answer | Correct | Why |
|-------|-----------|---------|-----|
| Time  | O(n)      | O(n)    | Correct: one pass over both strings, then 26 checks. `n` is the string length. |
| Space | O(1)      | O(1)    | Correct: the array always has 26 slots, and `bytes()` doesn't copy the strings. |

## Code analysis

- `s.len() != t.len()` rejects different lengths in O(1). It is also required for
  correctness, because `zip` stops at the shorter string and would ignore the rest.
- `[0i32; 26]` is a fixed-size array on the stack, one counter per lowercase letter.
- `s.bytes().zip(t.bytes())` walks both strings together without allocating.
- `(a - b'a') as usize` maps `a`–`z` to indexes 0–25.
- Adding for `s` and subtracting for `t` lets one array compare both frequencies.
- `count.iter().all(|&c| c == 0)` is true only if every letter balanced out.

## Rust review

**Date:** 2026-12-03 · **Score:** 9/10 (solution 1: 6/10)

| Category       | Score | Why |
|----------------|:-----:|-----|
| Correctness    | 3/3   | All tests pass; right for every input within the lowercase English constraint. |
| Complexity     | 2/2   | O(n) time, O(1) space: optimal. |
| Idiomatic Rust | 3/3   | Fixed-size array, `bytes` + `zip`, no allocations, `all` for the final check. |
| Readability    | 1/2   | Clear flow, but the lowercase assumption and the role of the length check aren't written down. |

### Improvement points

1. Add a short comment saying the input must be `a`–`z`; any other byte makes the function panic.
2. Add a comment that the length check is needed because `zip` truncates, so nobody removes it as "just an optimization".

### Rust concept to study

**How `zip` and fixed-size arrays behave.** `zip` ends as soon as either iterator
ends, and array indexing is bounds-checked, so a bad index panics instead of reading
other memory. Both shape what this solution must guarantee.
[Iterator::zip](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.zip)

## Notes

- Compared with solution 1: O(n log n) time and O(n) space become O(n) and O(1).
- The trade-off is generality: sorting works with any Unicode text, this version only
  with lowercase English letters. A `HashMap<char, i32>` would handle Unicode in O(n)
  average time.
