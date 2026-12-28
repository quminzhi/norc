// 45. Jump Game II (Medium)
// https://leetcode.com/problems/jump-game-ii/
//
// Start at index 0 of a nonempty array. From i, a jump can advance between one and nums[i]
// positions while staying in bounds. Return the fewest jumps that reach the final index. Jump
// lengths are nonnegative and a path to the end is guaranteed.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn jump(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0045.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn examples() {
    assert_eq!(Solution::jump(vec![2, 3, 1, 1, 4]), 2);
    assert_eq!(Solution::jump(vec![2, 3, 0, 1, 4]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn already_there_or_one_jump() {
    assert_eq!(Solution::jump(vec![0]), 0);
    assert_eq!(Solution::jump(vec![9]), 0);
    assert_eq!(Solution::jump(vec![1, 0]), 1);
    assert_eq!(Solution::jump(vec![5, 0, 0, 0]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn choose_a_landing_index() {
    assert_eq!(Solution::jump(vec![1, 1, 1, 1, 1]), 4);
    assert_eq!(Solution::jump(vec![2, 4, 0, 0, 0, 0]), 2);
    assert_eq!(Solution::jump(vec![2, 1, 2, 0, 1]), 2);
}
