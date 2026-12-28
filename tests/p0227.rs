// 227. Basic Calculator II (Medium)
// https://leetcode.com/problems/basic-calculator-ii/
//
// Evaluate a valid expression with nonnegative decimal integers, spaces and binary +, -, *
// and /. Multiplication and division bind more tightly than addition and subtraction. Within
// each precedence level evaluate left to right. Division truncates toward zero. There are no
// parentheses, every divisor is nonzero and all intermediate values fit i32.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn calculate(s: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0227.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0227")]
fn precedence_and_signs() {
    assert_eq!(Solution::calculate("3+2*2".to_owned()), 7);
    assert_eq!(Solution::calculate(" 3/2 ".to_owned()), 1);
    assert_eq!(Solution::calculate(" 3+5 / 2 ".to_owned()), 5);
    assert_eq!(Solution::calculate("14-3/2".to_owned()), 13);
    assert_eq!(Solution::calculate("2-5*3+12/5".to_owned()), -11);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0227")]
fn left_associative() {
    assert_eq!(Solution::calculate("18/3/2".to_owned()), 3);
    assert_eq!(Solution::calculate("12/5*3".to_owned()), 6);
    assert_eq!(Solution::calculate("42".to_owned()), 42);
    assert_eq!(Solution::calculate("0+0".to_owned()), 0);
    assert_eq!(Solution::calculate("2147483647".to_owned()), i32::MAX);
}
