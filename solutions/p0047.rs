// 47. Permutations II
// Idea: Start sorted and advance through lexicographic successors, so equal items never create duplicate rows.
// Time: O(n log n + n * k) for k unique permutations. Space: O(log n) auxiliary.

impl Solution {
    pub fn permute_unique(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort_unstable();
        let mut result = Vec::new();
        loop {
            result.push(nums.clone());
            let Some(i) = nums.windows(2).rposition(|w| w[0] < w[1]) else {
                break;
            };
            let j = nums.iter().rposition(|&x| x > nums[i]).unwrap();
            nums.swap(i, j);
            nums[i + 1..].reverse();
        }
        result
    }
}
