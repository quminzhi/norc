// 306. Additive Number (Medium)
// https://leetcode.com/problems/additive-number/
//
// Can the entire input of 1 to 35 decimal digits be split into at least three numbers such
// that each number after the first two is their preceding pair sum? Each part must be
// nonempty and cannot have leading zeroes unless it is exactly "0".

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_additive_number(num: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0306.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0306")]
fn valid_sequences() {
    assert!(Solution::is_additive_number("112358".to_owned()));
    assert!(Solution::is_additive_number("199100199".to_owned()));
    assert!(Solution::is_additive_number("000".to_owned()));
    assert!(Solution::is_additive_number("101".to_owned()));
    assert!(Solution::is_additive_number("12122436".to_owned()));
    assert!(Solution::is_additive_number(
        "429496729614294967297".to_owned()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0306")]
fn invalid_boundaries() {
    assert!(!Solution::is_additive_number("12".to_owned()));
    assert!(!Solution::is_additive_number("0123".to_owned()));
    assert!(!Solution::is_additive_number("1023".to_owned()));
    assert!(!Solution::is_additive_number("112359".to_owned()));
    assert!(!Solution::is_additive_number("1203".to_owned()));
    assert!(!Solution::is_additive_number("0001".to_owned()));
}
