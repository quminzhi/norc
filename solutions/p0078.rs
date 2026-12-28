// 78. Subsets
// Idea: Double the subset collection for each new element by adding it to a copy of every old subset.
// Time: O(n * 2^n). Space: O(n * 2^n) including output.

impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut sets = vec![Vec::new()];
        for num in nums {
            for i in 0..sets.len() {
                let mut next = sets[i].clone();
                next.push(num);
                sets.push(next);
            }
        }
        sets
    }
}
