struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0029")]
fn truncate_toward_zero() {
    assert_eq!(Solution::divide(10, 3), 3);
    assert_eq!(Solution::divide(7, -3), -2);
    assert_eq!(Solution::divide(-7, 3), -2);
    assert_eq!(Solution::divide(-7, -3), 2);
    assert_eq!(Solution::divide(1, 2), 0);
    assert_eq!(Solution::divide(0, -5), 0);
    assert_eq!(Solution::divide(12, 4), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0029")]
fn extreme_operands() {
    assert_eq!(Solution::divide(i32::MIN, -1), i32::MAX);
    assert_eq!(Solution::divide(i32::MIN, 1), i32::MIN);
    assert_eq!(Solution::divide(i32::MIN, 2), -1_073_741_824);
    assert_eq!(Solution::divide(i32::MIN, i32::MIN), 1);
    assert_eq!(Solution::divide(i32::MAX, i32::MIN), 0);
    assert_eq!(Solution::divide(i32::MAX, 1), i32::MAX);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0029")]
fn divisors_near_the_signed_limits() {
    for (a, b, expected) in [
        (i32::MIN, i32::MAX, -1),
        (i32::MAX, -1, -i32::MAX),
        (i32::MIN, -2, 1_073_741_824),
        (i32::MAX, 2, 1_073_741_823),
        (i32::MIN, 3, -715_827_882),
        (i32::MIN + 1, i32::MIN, 0),
        (i32::MAX, i32::MAX, 1),
        (0, i32::MIN, 0),
    ] {
        assert_eq!(Solution::divide(a, b), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0029")]
fn all_small_signed_quotients_match_rust_truncation() {
    for a in -48..=48 {
        for b in -12..=12 {
            if b != 0 {
                assert_eq!(Solution::divide(a, b), a / b, "{a} divided by {b}");
            }
        }
    }
}
