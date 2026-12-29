struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn rotated_with_repetitions() {
    assert!(Solution::search(vec![2, 5, 6, 0, 0, 1, 2], 0));
    assert!(!Solution::search(vec![2, 5, 6, 0, 0, 1, 2], 3));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn equal_endpoints_hide_the_pivot() {
    assert!(Solution::search(vec![1, 0, 1, 1, 1], 0));
    assert!(Solution::search(vec![1, 1, 1, 0, 1], 0));
    assert!(Solution::search(vec![4; 9], 4));
    assert!(!Solution::search(vec![4; 9], 3));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn single_and_unrotated() {
    assert!(Solution::search(vec![-3], -3));
    assert!(!Solution::search(vec![-3], 0));
    assert!(Solution::search(vec![-4, -4, -1, 2], 2));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn every_rotation_of_two_runs_and_a_negative_singleton() {
    let mut nums = vec![-5, -2, -2, -2, 0, 0, 7, 9, 9];
    for _ in 0..nums.len() {
        for target in [-6, -5, -2, -1, 0, 1, 7, 8, 9, 10] {
            assert_eq!(
                Solution::search(nums.clone(), target),
                nums.contains(&target),
                "{nums:?}, target={target}"
            );
        }
        nums.rotate_left(1);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn one_outlier_among_equal_values_on_either_side_of_midpoint() {
    for index in [0, 1, 2499, 2500, 4998, 4999] {
        let mut nums = vec![7; 5000];
        nums[index] = -7;
        assert!(Solution::search(nums.clone(), -7), "index {index}");
        assert!(!Solution::search(nums, 0));
    }
}
