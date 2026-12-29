#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0307")]
fn replace_and_restore() {
    let mut a = NumArray::new(vec![1, 3, 5]);
    assert_eq!(a.sum_range(0, 2), 9);
    a.update(1, 2);
    assert_eq!(a.sum_range(0, 2), 8);
    a.update(1, 2);
    assert_eq!(a.sum_range(1, 1), 2);
    a.update(1, 3);
    assert_eq!(a.sum_range(0, 2), 9);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0307")]
fn boundaries_and_negatives() {
    let mut a = NumArray::new(vec![1]);
    a.update(0, -7);
    assert_eq!(a.sum_range(0, 0), -7);
    let mut b = NumArray::new(vec![4, 8, -9, 3]);
    b.update(0, -1);
    b.update(3, 10);
    assert_eq!(b.sum_range(1, 2), -1);
    assert_eq!(b.sum_range(0, 3), 8);
    assert_eq!(b.sum_range(2, 3), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0307")]
fn every_range_after_each_replacement() {
    let mut values = [8, 0, -1, 5, 5, -4, 9];
    let mut sums = NumArray::new(values.to_vec());
    for (i, value) in [
        (6, -9),
        (0, 0),
        (3, -1),
        (6, -9),
        (6, 9),
        (0, 8),
        (2, 0),
        (5, 100),
    ] {
        values[i] = value;
        sums.update(i as i32, value);
        for l in 0..values.len() {
            for r in l..values.len() {
                let expected: i32 = values[l..=r].iter().sum();
                assert_eq!(
                    sums.sum_range(l as i32, r as i32),
                    expected,
                    "{values:?}, {l}..={r}"
                );
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0307")]
fn updates_around_power_of_two_boundaries() {
    for size in [2, 3, 7, 8, 9, 15, 16, 17] {
        let mut a = NumArray::new(vec![0; size]);
        let end = size as i32 - 1;
        a.update(0, 100);
        a.update(end, -100);
        assert_eq!(a.sum_range(0, end), 0);
        assert_eq!(a.sum_range(0, end - 1), 100);
        assert_eq!(a.sum_range(1, end), -100);
        a.update(end, 0);
        assert_eq!(a.sum_range(0, end), 100);
    }
}
