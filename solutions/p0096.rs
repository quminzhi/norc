// 96. Unique Binary Search Trees
// Idea: Sum the products of left and right subtree counts for every possible root rank.
// Time: O(n^2). Space: O(n).

impl Solution {
    pub fn num_trees(n: i32) -> i32 {
        let n = n as usize;
        let mut counts = vec![0; n + 1];
        counts[0] = 1;
        for size in 1..=n {
            counts[size] = (0..size)
                .map(|left| counts[left] * counts[size - 1 - left])
                .sum();
        }
        counts[n]
    }
}
