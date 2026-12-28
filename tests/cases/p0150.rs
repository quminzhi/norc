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
