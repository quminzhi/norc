struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0292")]
fn inside_one_round() {
    assert!(Solution::can_win_nim(1));
    assert!(Solution::can_win_nim(2));
    assert!(Solution::can_win_nim(3));
    assert!(!Solution::can_win_nim(4));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0292")]
fn larger_games() {
    assert!(Solution::can_win_nim(5));
    assert!(!Solution::can_win_nim(8));
    assert!(!Solution::can_win_nim(12));
    assert!(Solution::can_win_nim(2147483647));
}
