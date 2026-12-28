struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn examples() {
    assert_eq!(Solution::jump(vec![2, 3, 1, 1, 4]), 2);
    assert_eq!(Solution::jump(vec![2, 3, 0, 1, 4]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn already_there_or_one_jump() {
    assert_eq!(Solution::jump(vec![0]), 0);
    assert_eq!(Solution::jump(vec![9]), 0);
    assert_eq!(Solution::jump(vec![1, 0]), 1);
    assert_eq!(Solution::jump(vec![5, 0, 0, 0]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn choose_a_landing_index() {
    assert_eq!(Solution::jump(vec![1, 1, 1, 1, 1]), 4);
    assert_eq!(Solution::jump(vec![2, 4, 0, 0, 0, 0]), 2);
    assert_eq!(Solution::jump(vec![2, 1, 2, 0, 1]), 2);
}
