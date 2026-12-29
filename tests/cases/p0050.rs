struct Solution;

#[track_caller]
fn check(x: f64, n: i32, expected: f64) {
    let actual = Solution::my_pow(x, n);
    let tolerance = 1e-5 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "{x}^{n} returned {actual}, expected {expected}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0050")]
fn positive_powers() {
    check(2.0, 10, 1024.0);
    check(2.1, 3, 9.261);
    check(0.0, 3, 0.0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0050")]
fn zero_and_negative_exponents() {
    check(2.0, -2, 0.25);
    check(-2.0, -3, -0.125);
    check(3.75, 0, 1.0);
    check(-2.0, 4, 16.0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0050")]
fn extreme_exponents() {
    check(-1.0, i32::MIN, 1.0);
    check(-1.0, i32::MAX, -1.0);
    check(2.0, i32::MIN, 0.0);
    check(1.00001, 100000, 2.7182682371922975);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0050")]
fn reciprocal_and_sign_for_fractional_bases() {
    check(-0.5, -3, -8.0);
    check(-0.5, -4, 16.0);
    check(-0.25, 3, -0.015625);
    check(0.1, -4, 10_000.0);
    check(-10.0, 4, 10_000.0);
    check(-99.99, 1, -99.99);
    check(-0.125, 0, 1.0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0050")]
fn very_large_exponents_near_unit_magnitude() {
    for (x, n) in [
        (1.000000001_f64, i32::MIN),
        (0.999999999, i32::MAX),
        (-1.000000001, i32::MAX),
        (-0.999999999, i32::MIN + 1),
    ] {
        let magnitude = (x.abs().ln() * f64::from(n)).exp();
        let expected = if x < 0.0 && n % 2 != 0 {
            -magnitude
        } else {
            magnitude
        };
        check(x, n, expected);
    }
}
