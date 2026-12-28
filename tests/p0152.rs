// 152. Maximum Product Subarray (Medium)
// https://leetcode.com/problems/maximum-product-subarray/
//
// Find the maximum product attainable by a nonempty contiguous subarray. A single element is
// a valid subarray. Products fit in a signed 32-bit integer. There are 1 to 20,000 integers,
// each from -10 through 10.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0152.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0152")]
fn mixed_signs() {
    assert_eq!(Solution::max_product(vec![2, 3, -2, 4]), 6);
    assert_eq!(Solution::max_product(vec![-2, 3, -4]), 24);
    assert_eq!(Solution::max_product(vec![-2, -3, -4]), 12);
    assert_eq!(Solution::max_product(vec![-1, -2, -9, -6]), 108);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0152")]
fn zero_separates_runs() {
    assert_eq!(Solution::max_product(vec![-2, 0, -1]), 0);
    assert_eq!(Solution::max_product(vec![0, -2, -3, 0, 2]), 6);
    assert_eq!(Solution::max_product(vec![0, 2, 0, 3, 0]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0152")]
fn nonempty_is_required() {
    assert_eq!(Solution::max_product(vec![-9]), -9);
    assert_eq!(Solution::max_product(vec![0]), 0);
    assert_eq!(Solution::max_product(vec![7]), 7);
    assert_eq!(
        Solution::max_product(vec![10, 10, 10, 10, 10, 10, 10, 10, 10]),
        1000000000
    );
}
