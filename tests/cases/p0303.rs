#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0303")]
fn overlapping_queries() {
    let a = NumArray::new(vec![-2, 0, 3, -5, 2, -1]);
    assert_eq!(a.sum_range(0, 2), 1);
    assert_eq!(a.sum_range(2, 5), -1);
    assert_eq!(a.sum_range(0, 5), -3);
    assert_eq!(a.sum_range(3, 3), -5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0303")]
fn boundaries() {
    let a = NumArray::new(vec![7]);
    assert_eq!(a.sum_range(0, 0), 7);
    let b = NumArray::new(vec![10, -10, 0]);
    assert_eq!(b.sum_range(0, 2), 0);
    assert_eq!(b.sum_range(1, 2), -10);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0303")]
fn all_ranges_with_cancelling_prefixes() {
    for values in [
        vec![-5, 5, -5, 5, 0, 0, 7],
        vec![-9, -1, -8, -2, -7],
        vec![0, 0, 0, 0],
        vec![10000, -10000],
    ] {
        let sums = NumArray::new(values.clone());
        for left in 0..values.len() {
            for right in left..values.len() {
                let expected: i32 = values[left..=right].iter().sum();
                assert_eq!(
                    sums.sum_range(left as i32, right as i32),
                    expected,
                    "{values:?}, {left}..={right}"
                );
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0303")]
fn independent_long_arrays_keep_both_endpoints() {
    let pos = NumArray::new(vec![10_000; 10_000]);
    let neg = NumArray::new(vec![-10_000; 10_000]);
    for (l, r) in [(0, 9999), (9999, 9999), (0, 0), (1, 9998), (0, 9999)] {
        let total = (r - l + 1) * 10_000;
        assert_eq!(pos.sum_range(l, r), total);
        assert_eq!(neg.sum_range(l, r), -total);
    }
}
