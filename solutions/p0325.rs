// 325. Maximum Size Subarray Sum Equals k
// Idea: Record the earliest index of every prefix sum. Subtract k to find the longest match
// ending here.
// Time: O(n) expected. Space: O(n).

impl Solution {
    pub fn max_sub_array_len(nums: Vec<i32>, k: i32) -> i32 {
        let mut first = std::collections::HashMap::from([(0_i64, 0)]);
        let (mut prefix, mut best) = (0_i64, 0);
        for (i, x) in nums.into_iter().enumerate() {
            prefix += i64::from(x);
            if let Some(&j) = first.get(&(prefix - i64::from(k))) {
                best = best.max(i + 1 - j);
            }
            first.entry(prefix).or_insert(i + 1);
        }
        best as i32
    }
}
