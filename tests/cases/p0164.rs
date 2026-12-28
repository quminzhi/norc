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
