struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0275")]
fn crossing_point() {
    assert_eq!(Solution::h_index(vec![0, 1, 3, 5, 6]), 3);
    assert_eq!(Solution::h_index(vec![1, 2, 100]), 2);
    assert_eq!(Solution::h_index(vec![2, 2, 2, 2]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0275")]
fn boundaries() {
    assert_eq!(Solution::h_index(vec![0]), 0);
    assert_eq!(Solution::h_index(vec![0, 0]), 0);
    assert_eq!(Solution::h_index(vec![7]), 1);
    assert_eq!(Solution::h_index(vec![3, 8, 9]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0275")]
fn skipped_thresholds_and_plateaus() {
    for (counts, h) in [
        (vec![0, 7], 1),
        (vec![1, 1, 1000, 1000], 2),
        (vec![0, 0, 3, 3, 3, 3], 3),
        (vec![0, 1, 1, 1, 2], 1),
        (vec![0, 4, 4, 4, 7], 4),
        (vec![0, 0, 0, 0, 0], 0),
    ] {
        assert_eq!(Solution::h_index(counts), h);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0275")]
fn transition_across_power_of_two_lengths() {
    for n in [31, 32, 33, 99_999, 100_000] {
        for h in [1, (n / 2).min(999), (n - 1).min(1000)] {
            let mut papers = vec![0; n];
            papers[n - h..].fill(1000);
            assert_eq!(Solution::h_index(papers), h as i32, "n={n}, h={h}");
        }
    }
}
