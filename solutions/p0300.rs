// 300. Longest Increasing Subsequence
// Idea: Store the smallest possible final value for each length. Binary search for the first
// tail at least as large as the next value, then replace it or append.
// Time: O(n log n). Space: O(n).

impl Solution {
    pub fn length_of_lis(nums: Vec<i32>) -> i32 {
        let mut tails = Vec::new();
        for x in nums {
            let i = tails.partition_point(|&v| v < x);
            if i == tails.len() {
                tails.push(x);
            } else {
                tails[i] = x;
            }
        }
        tails.len() as i32
    }
}
