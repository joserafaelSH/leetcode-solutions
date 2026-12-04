// 1. Two Sum
// https://leetcode.com/problems/two-sum/
// https://neetcode.io/problems/two-integer-sum/
//
// Time:  O(n) average, n = nums.len()
// Space: O(n)

pub struct Solution;

use std::collections::HashMap;
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut h : HashMap<i32, i32> = HashMap::new();
        let mut i = 0;
        for (i, &n) in nums.iter().enumerate() {
            if let Some(&j) = h.get(&n) {
                return vec![j, i as i32];
            }
            h.insert(target - n, i as i32);
        }

        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::two_sum(vec![3, 4, 5, 6], 7), vec![0, 1]);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::two_sum(vec![4, 5, 6], 10), vec![0, 2]);
    }

    #[test]
    fn example_3() {
        assert_eq!(Solution::two_sum(vec![5, 5], 10), vec![0, 1]);
    }

    #[test]
    fn does_not_reuse_an_element() {
        assert_eq!(Solution::two_sum(vec![3, 2, 4], 6), vec![1, 2]);
    }

    #[test]
    fn negatives() {
        assert_eq!(Solution::two_sum(vec![-1, -2, -3, -4, -5], -8), vec![2, 4]);
    }

    #[test]
    fn no_pair() {
        assert!(Solution::two_sum(vec![], 0).is_empty());
        assert!(Solution::two_sum(vec![1], 2).is_empty());
    }
}
