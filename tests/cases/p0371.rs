struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0371")]
fn carry_chains() {
    assert_eq!(Solution::get_sum(1, 2), 3);
    assert_eq!(Solution::get_sum(7, 1), 8);
    assert_eq!(Solution::get_sum(511, 1), 512);
    assert_eq!(Solution::get_sum(1000, 1000), 2000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0371")]
fn mixed_signs_and_zero() {
    assert_eq!(Solution::get_sum(-3, -8), -11);
    assert_eq!(Solution::get_sum(-7, 7), 0);
    assert_eq!(Solution::get_sum(0, 0), 0);
    assert_eq!(Solution::get_sum(0, -64), -64);
    assert_eq!(Solution::get_sum(-1000, 999), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0371")]
fn carry_across_powers_of_two_in_both_directions() {
    for shift in 1..=9 {
        let n = 1 << shift;
        assert_eq!(Solution::get_sum(n - 1, 1), n);
        assert_eq!(Solution::get_sum(-n, -1), -n - 1);
        assert_eq!(Solution::get_sum(n, -n), 0);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0371")]
fn signed_operands_near_both_limits() {
    for a in [-1000, -999, -512, -255, -1, 0, 1, 128, 255, 512, 999, 1000] {
        for b in [-1000, -513, -127, -1, 0, 1, 127, 513, 1000] {
            assert_eq!(Solution::get_sum(a, b), a + b, "{a} + {b}");
        }
    }
}
