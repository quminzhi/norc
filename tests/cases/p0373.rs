struct Solution;

#[track_caller]
fn check(a: Vec<i32>, b: Vec<i32>, k: usize) {
    let mut frequencies = std::collections::HashMap::new();
    let mut sums = vec![];
    for &x in &a {
        for &y in &b {
            *frequencies.entry((x, y)).or_insert(0usize) += 1;
            sums.push(i64::from(x) + i64::from(y));
        }
    }
    sums.sort_unstable();
    sums.truncate(k);
    let result = Solution::k_smallest_pairs(a, b, k as i32);
    assert_eq!(result.len(), k);
    let mut actual = vec![];
    for pair in result {
        assert_eq!(pair.len(), 2);
        let (x, y) = (pair[0], pair[1]);
        let remaining = frequencies.get_mut(&(x, y)).expect("invalid value pair");
        assert!(*remaining > 0, "pair used too often");
        *remaining -= 1;
        actual.push(i64::from(x) + i64::from(y));
    }
    actual.sort_unstable();
    assert_eq!(actual, sums);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0373")]
fn different_row_lengths() {
    check(vec![1, 7, 11], vec![2, 4, 6], 3);
    check(vec![2], vec![3, 4, 5], 3);
    check(vec![-5, 0, 8], vec![-3], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0373")]
fn ties_multiplicity_and_extremes() {
    check(vec![1, 1, 2], vec![1, 2, 3], 4);
    check(vec![1, 2], vec![1, 2], 2);
    check(vec![0, 0], vec![0, 0], 4);
    check(
        vec![-1_000_000_000, 1_000_000_000],
        vec![-1_000_000_000, 1_000_000_000],
        2,
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0373")]
fn ties_at_every_cutoff_with_negative_sums() {
    for k in 1..=20 {
        check(vec![-5, -5, -1, 3], vec![-3, -2, 1, 1, 5], k);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0373")]
fn skewed_dimensions_and_extreme_sums() {
    for k in [1, 2, 7, 19, 36] {
        let narrow = vec![-1_000_000_000, 1_000_000_000];
        let wide: Vec<_> = (-9..9).collect();
        check(narrow.clone(), wide.clone(), k);
        check(wide, narrow, k);
    }
}
