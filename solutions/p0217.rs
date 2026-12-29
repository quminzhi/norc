// 217. Contains Duplicate
// Idea: Insert values into a set and stop when an insertion reports an existing entry.
// Time: O(n) expected. Space: O(n).
// Rust focus: The closure passed to any captures seen by mutable reference for repeated insertions.

impl Solution {
    pub fn contains_duplicate(nums: Vec<i32>) -> bool {
        let mut seen = std::collections::HashSet::new();
        nums.into_iter().any(|v| !seen.insert(v))
    }
}
