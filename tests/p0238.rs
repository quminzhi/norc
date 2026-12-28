// 238. Product of Array Except Self (Medium)
// https://leetcode.com/problems/product-of-array-except-self/
//
// Return one value per input position, the product of every entry except that position. The
// input has at least two elements, and prefix products, suffix products and answers fit i32.
// Do not divide. Use linear time, ideally with constant space beyond the returned vector.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0238.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0238")]
fn ordinary_products() {
    assert_eq!(
        Solution::product_except_self(vec![1, 2, 3, 4]),
        vec![24, 12, 8, 6]
    );
    assert_eq!(
        Solution::product_except_self(vec![-1, 2, -3]),
        vec![-6, 3, -2]
    );
    assert_eq!(Solution::product_except_self(vec![2, 2]), vec![2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0238")]
fn zero_factors() {
    assert_eq!(
        Solution::product_except_self(vec![-1, 1, 0, -3, 3]),
        vec![0, 0, 9, 0, 0]
    );
    assert_eq!(Solution::product_except_self(vec![0, 5]), vec![5, 0]);
    assert_eq!(
        Solution::product_except_self(vec![1, 0, 0, 3]),
        vec![0, 0, 0, 0]
    );
}
