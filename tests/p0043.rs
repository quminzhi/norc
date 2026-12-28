// 43. Multiply Strings (Medium)
// https://leetcode.com/problems/multiply-strings/
//
// Multiply two nonnegative decimal integers written as strings of up to 200 digits each.
// Return the exact decimal product, with no leading zero unless the product is zero. Inputs
// use the same convention. Do not parse a complete operand as an integer or rely on a
// big-integer library.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn multiply(num1: String, num2: String) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0043.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn ordinary_products() {
    assert_eq!(Solution::multiply("2".to_owned(), "3".to_owned()), "6");
    assert_eq!(
        Solution::multiply("123".to_owned(), "456".to_owned()),
        "56088"
    );
    assert_eq!(
        Solution::multiply("12".to_owned(), "105".to_owned()),
        "1260"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn zero_and_identity() {
    assert_eq!(Solution::multiply("0".to_owned(), "0".to_owned()), "0");
    assert_eq!(Solution::multiply("0".to_owned(), "738".to_owned()), "0");
    assert_eq!(
        Solution::multiply("5678".to_owned(), "1".to_owned()),
        "5678"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn carry_chains() {
    assert_eq!(Solution::multiply("99".to_owned(), "99".to_owned()), "9801");
    assert_eq!(
        Solution::multiply("123456789".to_owned(), "987654321".to_owned()),
        "121932631112635269"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn full_length_operands() {
    let a = "9".repeat(200);
    let b = format!("1{}", "0".repeat(199));
    let expected = format!("{a}{}", "0".repeat(199));
    assert_eq!(Solution::multiply(a, b), expected);
}
