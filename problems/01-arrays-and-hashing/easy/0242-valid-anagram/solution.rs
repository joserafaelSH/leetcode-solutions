// 242. Valid Anagram
// https://leetcode.com/problems/valid-anagram/
// https://neetcode.io/problems/is-anagram/question
//
// Time:  O(n log n + m log m), n = s length, m = t length
// Space: O(n + m)

pub struct Solution;

impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        let mut chars_s: Vec<char> = s.chars().collect();
        chars_s.sort();
        let sorted_s = chars_s.into_iter().collect::<String>();

        let mut chars_t: Vec<char> = t.chars().collect();
        chars_t.sort();
        let sorted_t = chars_t.into_iter().collect::<String>();

        return sorted_s == sorted_t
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
    fn non_ascii() {
        assert!(check("ação", "oãça"));
    }
}
