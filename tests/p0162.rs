// 162. Find Peak Element (Medium)
// https://leetcode.com/problems/find-peak-element/
//
// A peak is an index whose value is strictly larger than each existing immediate neighbor.
// Treat the two missing neighbors beyond the array as negative infinity. Return any peak's
// zero-based index in O(log n) time. The array has 1 to 1,000 signed 32-bit integers.
// Adjacent values are always different.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_peak_element(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0162.rs");

struct Solution;

fn check(nums: &[i32]) {
    let index = Solution::find_peak_element(nums.to_vec()) as usize;
    assert!(index < nums.len(), "invalid index {index} for {nums:?}");
    assert!(
        index == 0 || nums[index] > nums[index - 1],
        "left neighbor at {index} in {nums:?}"
    );
    assert!(
        index + 1 == nums.len() || nums[index] > nums[index + 1],
        "right neighbor at {index} in {nums:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0162")]
fn single_or_monotone() {
    check(&[i32::MIN]);
    check(&[1, 2]);
    check(&[2, 1]);
    check(&[-4, -3, -2, -1]);
    check(&[i32::MAX, 0, i32::MIN]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0162")]
fn one_interior_peak() {
    check(&[1, 2, 3, 1]);
    check(&[i32::MIN, -1, i32::MIN]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0162")]
fn accept_any_valid_peak() {
    check(&[1, 2, 1, 3, 5, 6, 4]);
    check(&[2, 1, 2]);
    check(&[3, 1, 2, 1, 3]);
}
