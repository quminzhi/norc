// 219. Contains Duplicate II
// Idea: Track each value's latest position. Its most recent occurrence minimizes the distance
// to the current index.
// Time: O(n) expected. Space: O(n).

impl Solution {
    pub fn contains_nearby_duplicate(nums: Vec<i32>, k: i32) -> bool {
        let mut last = std::collections::HashMap::new();
        for (i, x) in nums.into_iter().enumerate() {
            if let Some(j) = last.insert(x, i) {
                if i - j <= k as usize {
                    return true;
                }
            }
        }
        false
    }
}
