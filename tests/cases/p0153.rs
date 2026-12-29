struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0153")]
fn minimum_in_the_middle() {
    assert_eq!(Solution::find_min(vec![3, 4, 5, 1, 2]), 1);
    assert_eq!(Solution::find_min(vec![4, 5, 6, 7, 0, 1, 2]), 0);
    assert_eq!(Solution::find_min(vec![-1, 0, 1, -5, -3]), -5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0153")]
fn pivot_at_an_end() {
    assert_eq!(Solution::find_min(vec![11, 13, 15, 17]), 11);
    assert_eq!(Solution::find_min(vec![2, 3, 4, 1]), 1);
    assert_eq!(Solution::find_min(vec![5000, -5000, -1, 0]), -5000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0153")]
fn one_or_two_items() {
    assert_eq!(Solution::find_min(vec![2]), 2);
    assert_eq!(Solution::find_min(vec![2, 1]), 1);
    assert_eq!(Solution::find_min(vec![1, 2]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0153")]
fn every_rotation_for_even_and_odd_sizes() {
    for n in 3..=17 {
        let mut nums: Vec<_> = (0..n).map(|i| i * 7 - 111).collect();
        for _ in 0..n {
            assert_eq!(Solution::find_min(nums.clone()), -111, "{nums:?}");
            nums.rotate_left(1);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0153")]
fn extreme_values_near_the_binary_search_midpoint() {
    for pivot in [0, 1, 2499, 2500, 2501, 4999] {
        let mut nums: Vec<_> = (-5000..5000).step_by(2).collect();
        nums.rotate_right(pivot);
        assert_eq!(Solution::find_min(nums), -5000, "pivot {pivot}");
    }
}
