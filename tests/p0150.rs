// 150. Evaluate Reverse Polish Notation (Medium)
// https://leetcode.com/problems/evaluate-reverse-polish-notation/
//
// Evaluate the valid postfix expression in tokens. Each token is a signed integer or one of
// +, -, *, /. Each operator applies to the two preceding expressions in left-to-right order.
// Integer division truncates toward zero. There are at most 10,000 tokens, all intermediate
// values fit in a signed 32-bit integer, and no divisor is zero.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0150.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0150")]
fn nested_expressions() {
    assert_eq!(
        Solution::eval_rpn(vec![
            "2".into(),
            "1".into(),
            "+".into(),
            "3".into(),
            "*".into()
        ]),
        9
    );
    assert_eq!(
        Solution::eval_rpn(vec![
            "4".into(),
            "13".into(),
            "5".into(),
            "/".into(),
            "+".into()
        ]),
        6
    );
    assert_eq!(
        Solution::eval_rpn(vec![
            "10".into(),
            "6".into(),
            "9".into(),
            "3".into(),
            "+".into(),
            "-11".into(),
            "*".into(),
            "/".into(),
            "*".into(),
            "17".into(),
            "+".into(),
            "5".into(),
            "+".into()
        ]),
        22
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0150")]
fn operand_order_and_truncation() {
    assert_eq!(
        Solution::eval_rpn(vec!["3".into(), "10".into(), "-".into()]),
        -7
    );
    assert_eq!(
        Solution::eval_rpn(vec!["-7".into(), "3".into(), "/".into()]),
        -2
    );
    assert_eq!(
        Solution::eval_rpn(vec!["7".into(), "-3".into(), "/".into()]),
        -2
    );
    assert_eq!(
        Solution::eval_rpn(vec!["-1".into(), "2".into(), "/".into()]),
        0
    );
    assert_eq!(
        Solution::eval_rpn(vec!["-11".into(), "-5".into(), "/".into()]),
        2
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0150")]
fn single_integer() {
    assert_eq!(Solution::eval_rpn(vec!["-200".into()]), -200);
    assert_eq!(Solution::eval_rpn(vec!["0".into()]), 0);
}
