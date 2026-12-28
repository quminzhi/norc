// 347. Top K Frequent Elements
// Idea: Count occurrences in a map, group values by frequency, then take k values from the
// fullest frequencies down.
// Time: O(n) expected. Space: O(n).

impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut buckets = vec![Vec::new(); nums.len() + 1];
        let mut counts = std::collections::HashMap::new();
        for x in nums {
            *counts.entry(x).or_insert(0usize) += 1;
        }
        for (x, c) in counts {
            buckets[c].push(x);
        }
        buckets
            .into_iter()
            .rev()
            .flatten()
            .take(k as usize)
            .collect()
    }
}
