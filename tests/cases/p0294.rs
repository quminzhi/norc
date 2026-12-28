struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0294")]
fn winning_and_losing_runs() {
    assert!(Solution::can_win("++".to_owned()));
    assert!(Solution::can_win("+++".to_owned()));
    assert!(Solution::can_win("++++".to_owned()));
    assert!(!Solution::can_win("+++++".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0294")]
fn separated_runs() {
    assert!(!Solution::can_win("+".to_owned()));
    assert!(!Solution::can_win("----".to_owned()));
    assert!(!Solution::can_win("++-++".to_owned()));
    assert!(Solution::can_win("++--+".to_owned()));
    assert!(Solution::can_win("++-++-++".to_owned()));
}
