struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0069")]
fn zero_and_small_inputs() {
    assert_eq!(Solution::my_sqrt(0), 0);
    assert_eq!(Solution::my_sqrt(1), 1);
    assert_eq!(Solution::my_sqrt(2), 1);
    assert_eq!(Solution::my_sqrt(4), 2);
    assert_eq!(Solution::my_sqrt(8), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0069")]
fn around_perfect_squares() {
    assert_eq!(Solution::my_sqrt(15), 3);
    assert_eq!(Solution::my_sqrt(16), 4);
    assert_eq!(Solution::my_sqrt(17), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0069")]
fn near_the_integer_limit() {
    assert_eq!(Solution::my_sqrt(2147395599), 46339);
    assert_eq!(Solution::my_sqrt(2147395600), 46340);
    assert_eq!(Solution::my_sqrt(i32::MAX), 46340);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0069")]
fn rounding_changes_on_the_square_itself() {
    for root in [7, 10, 31, 99, 1024, 4095, 32_768, 46_339] {
        let square = root * root;
        assert_eq!(Solution::my_sqrt(square - 1), root - 1);
        assert_eq!(Solution::my_sqrt(square), root);
        assert_eq!(Solution::my_sqrt(square + 1), root);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0069")]
fn floor_inequalities_hold_across_the_input_range() {
    for x in (100..i32::MAX).step_by(7_654_321) {
        let root = i64::from(Solution::my_sqrt(x));
        let x = i64::from(x);
        assert!(
            root >= 0 && root * root <= x && (root + 1) * (root + 1) > x,
            "x={x}, root={root}"
        );
    }
}
