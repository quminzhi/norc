// 1. Two Sum
// Idea: Look up the complement before storing each index so a number never pairs with itself.
// Time: O(n) expected. Space: O(n).
// Rust focus: Matching Some(&j) copies the integer out of a borrowed map entry.

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen = std::collections::HashMap::new();
        for (i, x) in nums.into_iter().enumerate() {
            if let Some(&j) = seen.get(&(target - x)) {
                return vec![j, i as i32];
            }
            seen.insert(x, i as i32);
        }
        unreachable!("a pair is guaranteed")
    }
}
