// 229. Majority Element II
// Idea: Cancel triples of distinct values. At most two candidates survive, and a second pass
// confirms their frequencies.
// Time: O(n). Space: O(1) beyond output.

impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> Vec<i32> {
        let (mut a, mut b, mut x, mut y) = (0, 1, 0, 0);
        for &v in &nums {
            if v == a {
                x += 1;
            } else if v == b {
                y += 1;
            } else if x == 0 {
                a = v;
                x = 1;
            } else if y == 0 {
                b = v;
                y = 1;
            } else {
                x -= 1;
                y -= 1;
            }
        }
        [a, b]
            .into_iter()
            .filter(|v| nums.iter().filter(|&u| u == v).count() > nums.len() / 3)
            .collect()
    }
}
