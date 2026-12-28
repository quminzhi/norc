// 119. Pascal's Triangle II (Easy)
// https://leetcode.com/problems/pascals-triangle-ii/
//
// Return the row at zero-based index row_index in Pascal's triangle, for 0 <= row_index <=
// 33. Row zero contains just 1. Each following row starts and ends with 1 and has the sums of
// consecutive entries from the previous row in between. Aim for O(row_index) auxiliary space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn get_row(row_index: i32) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0119.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0119")]
fn zero_based_index() {
    assert_eq!(Solution::get_row(0), vec![1]);
    assert_eq!(Solution::get_row(1), vec![1, 1]);
    assert_eq!(Solution::get_row(2), vec![1, 2, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0119")]
fn even_and_odd_indices() {
    assert_eq!(Solution::get_row(3), vec![1, 3, 3, 1]);
    assert_eq!(Solution::get_row(4), vec![1, 4, 6, 4, 1]);
    assert_eq!(Solution::get_row(7), vec![1, 7, 21, 35, 35, 21, 7, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0119")]
fn largest_row() {
    assert_eq!(
        Solution::get_row(33),
        vec![
            1, 33, 528, 5456, 40920, 237336, 1107568, 4272048, 13884156, 38567100, 92561040,
            193536720, 354817320, 573166440, 818809200, 1037158320, 1166803110, 1166803110,
            1037158320, 818809200, 573166440, 354817320, 193536720, 92561040, 38567100, 13884156,
            4272048, 1107568, 237336, 40920, 5456, 528, 33, 1
        ]
    );
}
