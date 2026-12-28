struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0372")]
fn decimal_digits_and_zero_places() {
    assert_eq!(Solution::super_pow(2, vec![3]), 8);
    assert_eq!(Solution::super_pow(2, vec![1, 0]), 1024);
    assert_eq!(Solution::super_pow(2, vec![1, 0, 0]), 1178);
    assert_eq!(Solution::super_pow(5, vec![3, 0, 2]), 298);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0372")]
fn reduction_and_long_input() {
    assert_eq!(Solution::super_pow(1337, vec![9]), 0);
    assert_eq!(Solution::super_pow(i32::MAX, vec![2, 0, 0]), 1198);
    assert_eq!(Solution::super_pow(1, vec![9; 2000]), 1);
}
