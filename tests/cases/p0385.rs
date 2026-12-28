struct Solution;

#[derive(Debug, PartialEq, Eq)]
pub enum NestedInteger {
    Int(i32),
    List(Vec<NestedInteger>),
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0385")]
fn scalars_and_empty_lists() {
    use NestedInteger::*;
    assert_eq!(Solution::deserialize("324".into()), Int(324));
    assert_eq!(Solution::deserialize("-12".into()), Int(-12));
    assert_eq!(Solution::deserialize("[]".into()), List(vec![]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0385")]
fn sibling_lists_and_negative_values() {
    use NestedInteger::*;
    assert_eq!(
        Solution::deserialize("[0,1,-2]".into()),
        List(vec![Int(0), Int(1), Int(-2)])
    );
    assert_eq!(
        Solution::deserialize("[[],[[]]]".into()),
        List(vec![List(vec![]), List(vec![List(vec![])])])
    );
    assert_eq!(
        Solution::deserialize("[123,[-456,[789]]]".into()),
        List(vec![Int(123), List(vec![Int(-456), List(vec![Int(789)])])])
    );
}
