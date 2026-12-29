struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0033")]
fn both_sides_of_rotation() {
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 7), 3);
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 3), -1);
    assert_eq!(Solution::search(vec![3, 1], 1), 1);
    assert_eq!(Solution::search(vec![2, 3, 4, 5, 1], 2), 0);
    assert_eq!(Solution::search(vec![5, -2, 0, 3], 0), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0033")]
fn unrotated_or_single() {
    assert_eq!(Solution::search(vec![1], 0), -1);
    assert_eq!(Solution::search(vec![1], 1), 0);
    assert_eq!(Solution::search(vec![-8, -1, 0, 5], 5), 3);
    assert_eq!(Solution::search(vec![1, 3, 5], 2), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0033")]
fn every_rotation_with_targets_inside_and_between_values() {
    for len in 1..=12 {
        let mut nums: Vec<_> = (0..len).map(|i| 2 * i - 10).collect();
        for _ in 0..len {
            for target in -11..=14 {
                let expected = nums
                    .iter()
                    .position(|&x| x == target)
                    .map_or(-1, |i| i as i32);
                assert_eq!(
                    Solution::search(nums.clone(), target),
                    expected,
                    "{nums:?}, {target}"
                );
            }
            nums.rotate_left(1);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0033")]
fn pivot_near_either_end_of_a_full_array() {
    let mut nums: Vec<_> = (-2500..2500).collect();
    nums.rotate_left(1);
    assert_eq!(Solution::search(nums.clone(), -2500), 4999);
    assert_eq!(Solution::search(nums.clone(), 2499), 4998);
    nums.rotate_right(2);
    assert_eq!(Solution::search(nums.clone(), 2499), 0);
    assert_eq!(Solution::search(nums.clone(), -2500), 1);
    assert_eq!(Solution::search(nums, 2500), -1);
}
