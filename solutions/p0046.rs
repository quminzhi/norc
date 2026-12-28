// 46. Permutations
// Idea: Place each remaining element at the current position and undo the swap after recursion.
// Time: O(n * n!). Space: O(n) auxiliary.

impl Solution {
    pub fn permute(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn visit(nums: &mut [i32], start: usize, out: &mut Vec<Vec<i32>>) {
            if start == nums.len() {
                out.push(nums.to_vec());
                return;
            }
            for i in start..nums.len() {
                nums.swap(start, i);
                visit(nums, start + 1, out);
                nums.swap(start, i);
            }
        }
        let mut out = Vec::new();
        visit(&mut nums, 0, &mut out);
        out
    }
}
