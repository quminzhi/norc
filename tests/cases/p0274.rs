struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0274")]
fn varied_counts() {
    assert_eq!(Solution::h_index(vec![3, 0, 6, 1, 5]), 3);
    assert_eq!(Solution::h_index(vec![1, 3, 1]), 1);
    assert_eq!(Solution::h_index(vec![8, 3, 3, 3, 2]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0274")]
fn boundaries() {
    assert_eq!(Solution::h_index(vec![0]), 0);
    assert_eq!(Solution::h_index(vec![0, 0]), 0);
    assert_eq!(Solution::h_index(vec![1000]), 1);
    assert_eq!(Solution::h_index(vec![9, 8, 7]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0274")]
fn thresholds_amid_outliers() {
    for (counts, h) in [
        (vec![4, 4, 4, 0], 3),
        (vec![1, 0, 0, 1, 0], 1),
        (vec![2, 1000, 2, 0, 0, 999], 2),
        (vec![5, 5, 5, 5, 5], 5),
        (vec![6, 2, 4, 6, 4, 3], 4),
    ] {
        assert_eq!(Solution::h_index(counts), h);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0274")]
fn all_four_paper_distributions() {
    for mut code in 0..5_i32.pow(4) {
        let counts: Vec<_> = (0..4)
            .map(|_| {
                let count = code % 5;
                code /= 5;
                count
            })
            .collect();
        let h = Solution::h_index(counts.clone());
        assert!((0..=4).contains(&h));
        assert!(
            counts.iter().filter(|&&c| c >= h).count() >= h as usize,
            "{counts:?}"
        );
        assert!(
            counts.iter().filter(|&&c| c > h).count() <= h as usize,
            "{counts:?}"
        );
    }
}
