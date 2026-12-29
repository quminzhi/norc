struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0163")]
fn interior_and_trailing_gaps() {
    assert_eq!(
        Solution::find_missing_ranges(vec![0, 1, 3, 50, 75], 0, 99),
        vec![vec![2, 2], vec![4, 49], vec![51, 74], vec![76, 99]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![-2, 0, 1], -4, 2),
        vec![vec![-4, -3], vec![-1, -1], vec![2, 2]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0163")]
fn complete_coverage() {
    assert!(Solution::find_missing_ranges(vec![2], 2, 2).is_empty());
    assert!(Solution::find_missing_ranges(vec![1, 2, 3], 1, 3).is_empty());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0163")]
fn empty_or_widely_spaced() {
    assert_eq!(
        Solution::find_missing_ranges(vec![], 7, 7),
        vec![vec![7, 7]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![], -2, 2),
        vec![vec![-2, 2]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![-1000000000, 1000000000], -1000000000, 1000000000),
        vec![vec![-999999999, 999999999]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![3], 1, 3),
        vec![vec![1, 2]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0163")]
fn every_subset_of_a_short_signed_interval() {
    for mask in 0..128 {
        let nums: Vec<i32> = (-3..=3).filter(|x| mask & (1 << (x + 3)) != 0).collect();
        let mut expected: Vec<Vec<i32>> = Vec::new();
        for x in -3..=3 {
            if nums.contains(&x) {
                continue;
            }
            if let Some(pair) = expected.last_mut().filter(|pair| pair[1] + 1 == x) {
                pair[1] = x;
            } else {
                expected.push(vec![x, x]);
            }
        }
        assert_eq!(
            Solution::find_missing_ranges(nums.clone(), -3, 3),
            expected,
            "{nums:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0163")]
fn isolated_holes_at_extreme_endpoints() {
    let low = -1_000_000_000;
    let high = 1_000_000_000;
    assert_eq!(
        Solution::find_missing_ranges(vec![low + 1, high - 1], low, high),
        vec![vec![low, low], vec![low + 2, high - 2], vec![high, high]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![], low, high),
        vec![vec![low, high]]
    );
}
