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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0385")]
fn signed_scalars_next_to_empty_siblings() {
    use NestedInteger::*;
    for value in [-1_000_000, -100, -1, 0, 10, 1_000_000] {
        assert_eq!(Solution::deserialize(value.to_string()), Int(value));
        assert_eq!(
            Solution::deserialize(format!("[[],{value},[{value}],[]]")),
            List(vec![
                List(vec![]),
                Int(value),
                List(vec![Int(value)]),
                List(vec![])
            ])
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0385")]
fn close_many_lists_before_the_next_number() {
    use NestedInteger::*;
    for n in [1, 2, 7, 25, 100] {
        let nested = (0..n).fold(Int(-52), |acc, _| List(vec![acc]));
        let text = format!("[{}-52{},73]", "[".repeat(n), "]".repeat(n));
        assert_eq!(Solution::deserialize(text), List(vec![nested, Int(73)]));
    }
}
