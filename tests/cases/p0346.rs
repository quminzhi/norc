#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0346")]
fn repeated_wraparound_matches_the_last_window() {
    let stream = [
        100_000, -2, 7, -100_000, 8, 2, 2, 2, 0, -13, 15, -42, 7, 9, 10, -3, 0,
    ];
    for width in [1, 2, 3, 4, 7, 16, 17, 18] {
        let mut average = MovingAverage::new(width as i32);
        for (i, &value) in stream.iter().enumerate() {
            let start = (i + 1).saturating_sub(width);
            let sample = &stream[start..=i];
            let expected = f64::from(sample.iter().sum::<i32>()) / sample.len() as f64;
            let actual = average.next(value);
            assert!(
                (actual - expected).abs() < 1e-8,
                "width {width}, step {i}: {actual} vs {expected}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0346")]
fn two_streams_do_not_share_samples() {
    let mut a = MovingAverage::new(2);
    let mut b = MovingAverage::new(3);
    for (x, y, ma, mb) in [
        (0, 3, 0., 3.),
        (1, 6, 0.5, 4.5),
        (2, 9, 1.5, 6.),
        (-1, -3, 0.5, 4.),
    ] {
        assert_eq!(a.next(x), ma);
        assert_eq!(b.next(y), mb);
    }
}
