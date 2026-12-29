struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0228")]
fn consecutive_and_isolated() {
    assert_eq!(
        Solution::summary_ranges(vec![0, 1, 2, 4, 5, 7]),
        vec!["0->2".to_owned(), "4->5".to_owned(), "7".to_owned()]
    );
    assert_eq!(
        Solution::summary_ranges(vec![0, 2, 3, 4, 6, 8, 9]),
        vec![
            "0".to_owned(),
            "2->4".to_owned(),
            "6".to_owned(),
            "8->9".to_owned()
        ]
    );
    assert_eq!(
        Solution::summary_ranges(vec![-3, -2, -1, 0]),
        vec!["-3->0".to_owned()]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0228")]
fn empty_and_extreme() {
    assert!(Solution::summary_ranges(vec![]).is_empty());
    assert_eq!(Solution::summary_ranges(vec![1]), vec!["1".to_owned()]);
    assert_eq!(
        Solution::summary_ranges(vec![i32::MIN, i32::MAX]),
        vec!["-2147483648".to_owned(), "2147483647".to_owned()]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0228")]
fn consecutive_extreme_values_and_wide_gaps() {
    let lo = i32::MIN;
    let hi = i32::MAX;
    for (nums, want) in [
        (vec![lo, lo + 1], vec!["-2147483648->-2147483647"]),
        (vec![hi - 1, hi], vec!["2147483646->2147483647"]),
        (vec![lo, 0, hi], vec!["-2147483648", "0", "2147483647"]),
        (
            vec![lo, lo + 1, hi - 1, hi],
            vec!["-2147483648->-2147483647", "2147483646->2147483647"],
        ),
    ] {
        assert_eq!(Solution::summary_ranges(nums), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0228")]
fn runs_crossing_zero_and_final_singletons() {
    for (nums, want) in [
        (vec![-1, 0, 1], vec!["-1->1"]),
        (vec![-5, -3, -1, 1], vec!["-5", "-3", "-1", "1"]),
        (
            vec![-8, -7, -3, -2, -1, 1, 2, 4],
            vec!["-8->-7", "-3->-1", "1->2", "4"],
        ),
        (vec![0, 2, 3], vec!["0", "2->3"]),
    ] {
        assert_eq!(Solution::summary_ranges(nums), want);
    }
}
