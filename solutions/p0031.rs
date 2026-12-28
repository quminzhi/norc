// 31. Next Permutation
// Idea: Raise the rightmost possible pivot by the smallest amount, then reverse the descending suffix.
// Time: O(n). Space: O(1).

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn next_permutation(nums: &mut Vec<i32>) {
        let Some(i) = nums.windows(2).rposition(|w| w[0] < w[1]) else {
            nums.reverse();
            return;
        };
        let j = nums.iter().rposition(|&x| x > nums[i]).unwrap();
        nums.swap(i, j);
        nums[i + 1..].reverse();
    }
}
