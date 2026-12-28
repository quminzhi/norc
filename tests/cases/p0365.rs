struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0365")]
fn attainable_and_exact_capacity() {
    assert!(Solution::can_measure_water(3, 5, 4));
    assert!(Solution::can_measure_water(1, 2, 3));
    assert!(Solution::can_measure_water(4, 6, 8));
    assert!(Solution::can_measure_water(6, 6, 6));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0365")]
fn common_factor_or_too_large() {
    assert!(!Solution::can_measure_water(2, 6, 5));
    assert!(!Solution::can_measure_water(3, 5, 9));
    assert!(!Solution::can_measure_water(5, 5, 1));
}
