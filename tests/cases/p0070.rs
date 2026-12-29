struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn small_stairs() {
    assert_eq!(Solution::climb_stairs(1), 1);
    assert_eq!(Solution::climb_stairs(2), 2);
    assert_eq!(Solution::climb_stairs(3), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn mixed_stride_lengths() {
    assert_eq!(Solution::climb_stairs(4), 5);
    assert_eq!(Solution::climb_stairs(5), 8);
    assert_eq!(Solution::climb_stairs(10), 89);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn large_counts() {
    assert_eq!(Solution::climb_stairs(30), 1346269);
    assert_eq!(Solution::climb_stairs(45), 1836311903);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn choose_positions_for_the_two_step_moves() {
    for n in 6_i64..=39 {
        // With k double steps, exactly k of n-k moves are doubles.
        let mut ways = 0;
        for k in 0..=n / 2 {
            let mut combinations = 1;
            for i in 1..=k {
                combinations = combinations * (n - k - i + 1) / i;
            }
            ways += combinations;
        }
        assert_eq!(i64::from(Solution::climb_stairs(n as i32)), ways, "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn consecutive_counts_near_the_limit() {
    for (n, expected) in [
        (40, 165_580_141),
        (41, 267_914_296),
        (42, 433_494_437),
        (43, 701_408_733),
        (44, 1_134_903_170),
    ] {
        assert_eq!(Solution::climb_stairs(n), expected);
    }
}
