# 49. Group Anagrams

**Topic:** Arrays & Hashing · **Difficulty:** Medium ·
[LeetCode](https://leetcode.com/problems/group-anagrams/) · [NeetCode](https://neetcode.io/problems/anagram-groups)

## Problem

Given a list of lowercase words, put the words that are anagrams of each other in the
same group and return all the groups, in any order.

## My approach

The idea is to create one group for each set of words that are anagrams of each other.
The trick is to use the letter count as the hash key: all words with the same letter
count are anagrams.

## Complexity

|       | My answer | Correct | Why |
|-------|-----------|---------|-----|
| Time  | O(n · m) | O(n · m) average, n = number of words, m = longest word length | Correct with `m` as the word length: each word's bytes are read once, and building and hashing the 26-slot key is constant. |
| Space | At least O(26 · M) → O(M), M = number of groups ≤ n | O(n) | Partly right: the keys take O(26 · M), but the groups also hold one `String` handle per word, which is `n` of them. |

## Code analysis

- `HashMap<[u8; 26], Vec<String>>` maps a letter count to the words that have it. A
  fixed-size array implements `Hash` and `Eq`, so it works as a key with no heap allocation.
- `for s in strs` takes ownership of each word, so it can be moved into its group
  without a `clone()`.
- `s.bytes()` with `b - b'a'` turns each lowercase letter into an index from 0 to 25.
- `groups.entry(count).or_default().push(s)` does one lookup, creates an empty `Vec`
  for a new key, then appends the word.
- `groups.into_values().collect()` moves the groups out of the map and drops the keys.

## Rust review

**Date:** 2026-12-07 · **Score:** 10/10

| Category       | Score | Why |
|----------------|:-----:|-----|
| Correctness    | 3/3   | All tests pass, including empty input, empty string, duplicates and a 100-letter word. |
| Complexity     | 2/2   | O(n · m) average time and O(n) extra space: optimal time, since every letter must be read. |
| Idiomatic Rust | 3/3   | Moves instead of cloning, `bytes()` for ASCII, `entry().or_default()`, `into_values()`. |
| Readability    | 2/2   | Short, clear names and obvious control flow. |

### Improvement points

1. *Optional:* comment why `u8` is enough (words have at most 100 letters). Past 255 repeats of a letter it would overflow.
2. *Optional:* rename `count` to `counts`, since it holds 26 of them.

### Rust concept to study

**Integer overflow.** `count[..] += 1` on a `u8` panics in debug builds and silently
wraps in release builds. It is safe here only because of the problem's length limit;
for unbounded input, use a wider type or `checked_add`.
[The Book, ch. 3.2](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow)

## Notes

- Alternative: use each word's sorted letters as the key. O(n · m log m) time,
  O(n · m) space for the keys.
- Space lesson: count everything the loop stores, not only the keys. `push(s)` runs
  `n` times, even though it moves the word instead of copying its letters.
- Always say what each variable means: the per-word cost depends on the word length,
  not on the number of groups.
- Hashing is O(1) on average; heavy collisions would make lookups slower.
