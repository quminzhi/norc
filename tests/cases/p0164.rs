struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0164")]
fn unsorted_and_uneven_gaps() {
    assert_eq!(Solution::maximum_gap(vec![3, 6, 9, 1]), 3);
    assert_eq!(Solution::maximum_gap(vec![10, 1, 4, 8]), 4);
    assert_eq!(Solution::maximum_gap(vec![1, 4, 2, 20, 19]), 15);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0164")]
fn ties_and_short_inputs() {
    assert_eq!(Solution::maximum_gap(vec![10]), 0);
    assert_eq!(Solution::maximum_gap(vec![2, 2, 2]), 0);
    assert_eq!(Solution::maximum_gap(vec![7, 3]), 4);
    assert_eq!(Solution::maximum_gap(vec![9, 1, 9, 3, 3]), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0164")]
fn wide_ranges() {
    assert_eq!(Solution::maximum_gap(vec![0, 1000000000]), 1000000000);
    assert_eq!(Solution::maximum_gap(vec![999999999, 2, 1, 3]), 999999996);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0164")]
fn compare_irregular_duplicates_to_sorted_neighbors() {
    for len in 2..=65 {
        let v: Vec<i32> = (0..len).map(|i| (i * i * 23 + len * 17) % 137).collect();
        let mut sorted = v.clone();
        sorted.sort_unstable();
        let gap = sorted.windows(2).map(|w| w[1] - w[0]).max().unwrap();
        assert_eq!(Solution::maximum_gap(v), gap, "length {len}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0164")]
fn narrow_ranges_with_many_empty_or_crowded_buckets() {
    assert_eq!(Solution::maximum_gap(vec![4, 3, 4, 4, 3, 3, 3, 4, 4]), 1);
    assert_eq!(
        Solution::maximum_gap(vec![0, 20, 20, 20, 40, 80, 40, 60, 40]),
        20
    );
    let mut many = vec![1_000_000_000; 100_000];
    many[42] = 0;
    many[99_999] = 1;
    assert_eq!(Solution::maximum_gap(many), 999_999_999);
}
