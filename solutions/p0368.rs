// 368. Largest Divisible Subset
// Idea: Sort the numbers, extend the longest divisibility chain ending at each smaller
// divisor, then follow predecessor indices.
// Time: O(n^2). Space: O(n).

impl Solution {
    pub fn largest_divisible_subset(nums: Vec<i32>) -> Vec<i32> {
        let mut nums = nums;
        nums.sort_unstable();
        let mut length = vec![1; nums.len()];
        let mut parent = vec![None; nums.len()];
        let mut best = 0;
        for i in 0..nums.len() {
            for j in 0..i {
                if nums[i] % nums[j] == 0 && length[j] + 1 > length[i] {
                    length[i] = length[j] + 1;
                    parent[i] = Some(j);
                }
            }
            if length[i] > length[best] {
                best = i;
            }
        }
        let mut current = Some(best);
        let mut result = vec![];
        while let Some(i) = current {
            result.push(nums[i]);
            current = parent[i];
        }
        result
    }
}
