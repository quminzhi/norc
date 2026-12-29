struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0287")]
fn duplicated_twice() {
    assert_eq!(Solution::find_duplicate(vec![1, 3, 4, 2, 2]), 2);
    assert_eq!(Solution::find_duplicate(vec![3, 1, 3, 4, 2]), 3);
    assert_eq!(Solution::find_duplicate(vec![1, 1]), 1);
    assert_eq!(Solution::find_duplicate(vec![4, 3, 2, 1, 4]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0287")]
fn repeated_more_than_twice() {
    assert_eq!(Solution::find_duplicate(vec![3, 3, 3, 3, 3]), 3);
    assert_eq!(Solution::find_duplicate(vec![2, 4, 2, 2, 1]), 2);
    assert_eq!(Solution::find_duplicate(vec![1, 1, 2, 1, 4]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0287")]
fn all_extra_values_and_rotations() {
    for extra in 1..=8 {
        let mut nums: Vec<i32> = (1..=8).chain([extra]).collect();
        for _ in 0..nums.len() {
            assert_eq!(Solution::find_duplicate(nums.clone()), extra, "{nums:?}");
            nums.rotate_left(1);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0287")]
fn missing_values_make_a_sum_shortcut_unreliable() {
    for (input, duplicate) in [
        (vec![5, 5, 1, 5, 2, 5], 5),
        (vec![2, 6, 6, 6, 6, 6, 6], 6),
        (vec![1, 4, 5, 6, 1, 7, 1, 2], 1),
        (vec![4, 1, 3, 4, 4, 2, 6], 4),
    ] {
        assert_eq!(Solution::find_duplicate(input), duplicate);
    }
    let long_cycle = (1..=100_000).chain([50_001]).collect();
    assert_eq!(Solution::find_duplicate(long_cycle), 50_001);
}
