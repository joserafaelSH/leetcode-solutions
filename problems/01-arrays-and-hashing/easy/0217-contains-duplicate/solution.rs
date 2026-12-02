// 217. Contains Duplicate
// https://leetcode.com/problems/contains-duplicate/
// https://neetcode.io/problems/duplicate-integer/question
//
// Time:  O(n) average, n = nums.len()
// Space: O(n)

use std::collections::HashSet;

pub struct Solution;

impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        // Using hashSet as I will not use the value of a hashMap
        let mut seen = HashSet::with_capacity(nums.len());
        // into_iter is a for loop
        // .all() is an expression that will be run for each iteration
        // seen.insert(n) returns bool, true if the value not exists and
        // was inserted and false if value already exists. As we need to
        // check if it exists, just invert by ! the returned value.
        !nums.into_iter().all(|n| seen.insert(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert!(Solution::has_duplicate(vec![1, 2, 3, 3]));
    }

    #[test]
    fn example_2() {
        assert!(!Solution::has_duplicate(vec![1, 2, 3, 4]));
    }

    #[test]
    fn many_duplicates() {
        assert!(Solution::has_duplicate(vec![1, 1, 1, 3, 3, 4, 3, 2, 4, 2]));
    }

    #[test]
    fn empty() {
        assert!(!Solution::has_duplicate(vec![]));
    }

    #[test]
    fn single_element() {
        assert!(!Solution::has_duplicate(vec![7]));
    }

    #[test]
    fn negatives_and_extremes() {
        assert!(!Solution::has_duplicate(vec![i32::MIN, -1, 0, 1, i32::MAX]));
        assert!(Solution::has_duplicate(vec![i32::MIN, 0, i32::MIN]));
    }
}
