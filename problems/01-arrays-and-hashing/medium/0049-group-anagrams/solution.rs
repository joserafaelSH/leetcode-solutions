// 49. Group Anagrams
// https://leetcode.com/problems/group-anagrams/
// https://neetcode.io/problems/anagram-groups
//
// Time:  O(n * m) average, n = strs.len(), m = longest string length
// Space: O(n), the string contents are moved, not copied

pub struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<[u8; 26], Vec<String>> = HashMap::new();

        for s in strs {
            let mut count = [0u8; 26];
            for b in s.bytes() {
                count[(b - b'a') as usize] += 1;
            }
            groups.entry(count).or_default().push(s);
        }

        groups.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Groups and their members may come back in any order, so sort both before comparing.
    fn run(input: &[&str]) -> Vec<Vec<String>> {
        let strs = input.iter().map(|s| s.to_string()).collect();
        let mut groups = Solution::group_anagrams(strs);
        groups.iter_mut().for_each(|g| g.sort());
        groups.sort();
        groups
    }

    #[test]
    fn example_1() {
        assert_eq!(
            run(&["act", "pots", "tops", "cat", "stop", "hat"]),
            vec![vec!["act", "cat"], vec!["hat"], vec!["pots", "stop", "tops"]]
        );
    }

    #[test]
    fn example_2() {
        assert_eq!(run(&["x"]), vec![vec!["x"]]);
    }

    #[test]
    fn example_3() {
        assert_eq!(run(&[""]), vec![vec![""]]);
    }

    #[test]
    fn empty_input() {
        assert!(run(&[]).is_empty());
    }

    #[test]
    fn same_letters_different_counts() {
        assert_eq!(run(&["aab", "abb"]), vec![vec!["aab"], vec!["abb"]]);
    }

    #[test]
    fn keeps_duplicates() {
        assert_eq!(run(&["ab", "ab", "ba"]), vec![vec!["ab", "ab", "ba"]]);
    }

    #[test]
    fn longest_allowed_string() {
        let long = "z".repeat(100);
        assert_eq!(run(&[&long]), vec![vec![long.clone()]]);
    }
}
