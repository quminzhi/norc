// 165. Compare Version Numbers (Medium)
// https://leetcode.com/problems/compare-version-numbers/
//
// Compare two versions one revision at a time from the left. Each revision is a nonempty
// decimal integer between dots. Ignore leading zeros and treat omitted trailing revisions as
// zero. Return -1, 0, or 1 when the first version is smaller, equal, or larger respectively.
// Each string is a valid version and each revision fits in a signed 32-bit integer.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn compare_version(version1: String, version2: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0165.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn numeric_instead_of_lexical() {
    assert_eq!(Solution::compare_version("1.2".into(), "1.10".into()), -1);
    assert_eq!(Solution::compare_version("1.101".into(), "1.20".into()), 1);
    assert_eq!(
        Solution::compare_version("1.2147483647".into(), "1.1".into()),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn zeros_are_not_significant() {
    assert_eq!(Solution::compare_version("1.01".into(), "1.001".into()), 0);
    assert_eq!(Solution::compare_version("1.0".into(), "1.0.0.0".into()), 0);
    assert_eq!(Solution::compare_version("000".into(), "0.0.00".into()), 0);
    assert_eq!(Solution::compare_version("2".into(), "02".into()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn first_difference_wins() {
    assert_eq!(Solution::compare_version("0.1".into(), "1.0".into()), -1);
    assert_eq!(Solution::compare_version("1.0.0.1".into(), "1".into()), 1);
    assert_eq!(Solution::compare_version("4".into(), "4.0.01".into()), -1);
    assert_eq!(
        Solution::compare_version("3.0".into(), "2.999.999".into()),
        1
    );
}
