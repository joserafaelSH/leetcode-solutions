// 242. Valid Anagram (solution 2: frequency count)
// https://leetcode.com/problems/valid-anagram/
// https://neetcode.io/problems/is-anagram/question
//
// Time:  O(n), n = s length (t has the same length past the first check)
// Space: O(1)

pub struct Solution;

impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }
        let mut count = [0i32; 26];
        for (a, b) in s.bytes().zip(t.bytes()) {
            count[(a - b'a') as usize] += 1;
            count[(b - b'a') as usize] -= 1;
        }
        count.iter().all(|&c| c == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(s: &str, t: &str) -> bool {
        Solution::is_anagram(s.to_string(), t.to_string())
    }

    #[test]
    fn example_1() {
        assert!(check("racecar", "carrace"));
    }

    #[test]
    fn example_2() {
        assert!(!check("jar", "jam"));
    }

    #[test]
    fn empty() {
        assert!(check("", ""));
        assert!(!check("", "a"));
    }

    #[test]
    fn different_lengths() {
        assert!(!check("ab", "abb"));
    }

    #[test]
    fn same_letters_different_counts() {
        assert!(!check("aacc", "ccac"));
    }

    #[test]
    fn whole_alphabet() {
        assert!(check(
            "abcdefghijklmnopqrstuvwxyz",
            "zyxwvutsrqponmlkjihgfedcba"
        ));
    }
}
