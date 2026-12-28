// 90. Subsets II
// Idea: Sort and, on repeated values, extend only the subsets introduced by the previous copy.
// Time: O(n log n + n * k) for k unique subsets. Space: O(log n) auxiliary for sorting.

impl Solution {
    pub fn subsets_with_dup(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort_unstable();
        let mut sets = vec![Vec::new()];
        let mut previous_start = 0;
        for (i, &value) in nums.iter().enumerate() {
            let start = if i > 0 && nums[i - 1] == value {
                previous_start
            } else {
                0
            };
            previous_start = sets.len();
            for index in start..previous_start {
                let mut next = sets[index].clone();
                next.push(value);
                sets.push(next);
            }
        }
        sets
    }
}
