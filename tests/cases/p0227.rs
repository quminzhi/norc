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
