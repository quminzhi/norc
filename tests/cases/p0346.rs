fn check(size: i32, values: &[i32], expected: &[f64]) {
    let mut average = MovingAverage::new(size);
    for (&x, &mean) in values.iter().zip(expected) {
        assert!((average.next(x) - mean).abs() < 1e-8);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0346")]
fn warm_up_and_evict() {
    check(3, &[1, 10, 3, 5], &[1.0, 5.5, 14.0 / 3.0, 6.0]);
    check(2, &[1, 2, 3, 4], &[1.0, 1.5, 2.5, 3.5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0346")]
fn negative_values_and_window_limits() {
    check(1, &[-4, 0, 9], &[-4.0, 0.0, 9.0]);
    check(2, &[-5, 5, 5], &[-5.0, 0.0, 5.0]);
    check(10, &[6, 4], &[6.0, 5.0]);
}
