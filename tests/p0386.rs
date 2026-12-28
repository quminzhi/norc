// 386. Lexicographical Numbers (Medium)
// https://leetcode.com/problems/lexicographical-numbers/
//
// Return 1 through n in lexicographic order of their decimal representations. Use O(n) time
// and constant extra space beyond the returned vector. The upper bound n is at most 50,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn lexical_order(n: i32) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0386.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0386")]
fn single_digit() {
    assert_eq!(Solution::lexical_order(1), vec![1]);
    assert_eq!(Solution::lexical_order(9), vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0386")]
fn decimal_boundaries() {
    assert_eq!(
        Solution::lexical_order(10),
        vec![1, 10, 2, 3, 4, 5, 6, 7, 8, 9]
    );
    assert_eq!(
        Solution::lexical_order(13),
        vec![1, 10, 11, 12, 13, 2, 3, 4, 5, 6, 7, 8, 9]
    );
    assert_eq!(
        Solution::lexical_order(22),
        vec![1, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 2, 20, 21, 22, 3, 4, 5, 6, 7, 8, 9]
    );
    assert_eq!(
        Solution::lexical_order(101),
        vec![
            1, 10, 100, 101, 11, 12, 13, 14, 15, 16, 17, 18, 19, 2, 20, 21, 22, 23, 24, 25, 26, 27,
            28, 29, 3, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 4, 40, 41, 42, 43, 44, 45, 46, 47,
            48, 49, 5, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 6, 60, 61, 62, 63, 64, 65, 66, 67,
            68, 69, 7, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 8, 80, 81, 82, 83, 84, 85, 86, 87,
            88, 89, 9, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99
        ]
    );
}
