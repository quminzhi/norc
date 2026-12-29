struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0268")]
fn missing_inside() {
    assert_eq!(Solution::missing_number(vec![3, 0, 1]), 2);
    assert_eq!(Solution::missing_number(vec![9, 6, 4, 2, 3, 5, 7, 0, 1]), 8);
    assert_eq!(Solution::missing_number(vec![2, 0]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0268")]
fn endpoints() {
    assert_eq!(Solution::missing_number(vec![0]), 1);
    assert_eq!(Solution::missing_number(vec![1]), 0);
    assert_eq!(Solution::missing_number(vec![0, 1]), 2);
    assert_eq!(Solution::missing_number(vec![2, 1, 3]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0268")]
fn every_short_gap_is_found_after_reordering() {
    for n in 2..=16 {
        for gap in 0..=n {
            let mut nums: Vec<_> = (0..=n).filter(|&x| x != gap).collect();
            nums.reverse();
            nums.rotate_left(1);
            assert_eq!(Solution::missing_number(nums), gap, "n={n}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0268")]
fn wide_range_with_missing_endpoints_and_interior() {
    for gap in [0, 1, 4999, 5000, 9999, 10000] {
        let nums = (0..=10000).rev().filter(|&x| x != gap).collect();
        assert_eq!(Solution::missing_number(nums), gap);
    }
}
