struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0020")]
fn balanced_and_nested() {
    assert!(Solution::is_valid("()".to_owned()));
    assert!(Solution::is_valid("()[]{}".to_owned()));
    assert!(Solution::is_valid("{[()()]}".to_owned()));
    assert!(Solution::is_valid("([]){}".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0020")]
fn crossed_and_incomplete() {
    assert!(!Solution::is_valid("([)]".to_owned()));
    assert!(!Solution::is_valid("(]".to_owned()));
    assert!(!Solution::is_valid(")(".to_owned()));
    assert!(!Solution::is_valid("[".to_owned()));
    assert!(!Solution::is_valid("}{".to_owned()));
    assert!(!Solution::is_valid("(()".to_owned()));
    assert!(!Solution::is_valid("())".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0020")]
fn balanced_counts_can_still_be_invalid() {
    for s in ["(}{)", "({[}])", "(){}][", "{[(])}", "()[{}]([)]", "[[]]]["] {
        assert!(!Solution::is_valid(s.into()), "{s}");
    }
    for s in ["{}", "[{}([]){[]}]", "({[]}){[()]}"] {
        assert!(Solution::is_valid(s.into()), "{s}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0020")]
fn maximum_depth_and_error_near_the_end() {
    let nested = "(".repeat(5000) + &")".repeat(5000);
    assert!(Solution::is_valid(nested));
    assert!(Solution::is_valid("[]".repeat(5000)));
    assert!(!Solution::is_valid("{}".repeat(4999) + "[)"));
    assert!(!Solution::is_valid("(".repeat(5000) + &")".repeat(4999)));
}
