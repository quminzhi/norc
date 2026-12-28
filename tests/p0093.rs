// 93. Restore IP Addresses (Medium)
// https://leetcode.com/problems/restore-ip-addresses/
//
// Insert exactly three dots into a nonempty string of at most 20 decimal digits. Return all
// valid IPv4 addresses in any order, with no duplicates. Each of the four fields must be
// between 0 and 255 inclusive, with no leading zero unless the field itself is zero. Keep all
// digits in their original order.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn restore_ip_addresses(s: String) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0093.rs");

struct Solution;

fn check(s: &str, expected: &[&str]) {
    let mut actual = Solution::restore_ip_addresses(s.into());
    actual.sort_unstable();
    let mut expected = expected.to_vec();
    expected.sort_unstable();
    assert_eq!(actual, expected, "input: {s}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0093")]
fn alternative_splits() {
    check("25525511135", &["255.255.11.135", "255.255.111.35"]);
    check(
        "101023",
        &[
            "1.0.10.23",
            "1.0.102.3",
            "10.1.0.23",
            "10.10.2.3",
            "101.0.2.3",
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0093")]
fn zeros_and_field_limits() {
    check("0000", &["0.0.0.0"]);
    check("010010", &["0.10.0.10", "0.100.1.0"]);
    check("255255255255", &["255.255.255.255"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0093")]
fn impossible_inputs() {
    check("111", &[]);
    check("1111111111111", &[]);
    check("256256256256", &[]);
    check("00000", &[]);
}
