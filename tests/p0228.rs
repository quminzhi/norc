// 228. Summary Ranges (Easy)
// https://leetcode.com/problems/summary-ranges/
//
// Summarize a strictly increasing array of signed 32-bit integers using the fewest inclusive
// ranges covering exactly the given numbers in ascending order. Format a singleton as "a" and
// a longer range as "a->b". The input may be empty.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn summary_ranges(nums: Vec<i32>) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0228.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0228")]
fn consecutive_and_isolated() {
    assert_eq!(
        Solution::summary_ranges(vec![0, 1, 2, 4, 5, 7]),
        vec!["0->2".to_owned(), "4->5".to_owned(), "7".to_owned()]
    );
    assert_eq!(
        Solution::summary_ranges(vec![0, 2, 3, 4, 6, 8, 9]),
        vec![
            "0".to_owned(),
            "2->4".to_owned(),
            "6".to_owned(),
            "8->9".to_owned()
        ]
    );
    assert_eq!(
        Solution::summary_ranges(vec![-3, -2, -1, 0]),
        vec!["-3->0".to_owned()]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0228")]
fn empty_and_extreme() {
    assert!(Solution::summary_ranges(vec![]).is_empty());
    assert_eq!(Solution::summary_ranges(vec![1]), vec!["1".to_owned()]);
    assert_eq!(
        Solution::summary_ranges(vec![i32::MIN, i32::MAX]),
        vec!["-2147483648".to_owned(), "2147483647".to_owned()]
    );
}
