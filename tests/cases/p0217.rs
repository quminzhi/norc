struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0217")]
fn duplicates() {
    assert!(Solution::contains_duplicate(vec![1, 2, 3, 1]));
    assert!(Solution::contains_duplicate(vec![3, 3]));
    assert!(Solution::contains_duplicate(vec![-1, 0, 1, -1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0217")]
fn distinct() {
    assert!(!Solution::contains_duplicate(vec![1, 2, 3, 4]));
    assert!(!Solution::contains_duplicate(vec![0]));
    assert!(!Solution::contains_duplicate(vec![-1000000000, 1000000000]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0217")]
fn repeated_at_first_middle_or_last_position() {
    for i in 0..6 {
        let mut nums = vec![900, -4, 0, 300, 17, -999];
        nums.insert(i, 17);
        assert!(Solution::contains_duplicate(nums), "duplicate at {i}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0217")]
fn distant_equal_values_and_opposite_signs() {
    let mut nums: Vec<_> = (-512..=512).collect();
    assert!(!Solution::contains_duplicate(nums.clone()));
    nums.push(-512);
    assert!(Solution::contains_duplicate(nums));
    assert!(!Solution::contains_duplicate(vec![
        999_999_999,
        -999_999_999,
        0,
        1,
        -1
    ]));
    assert!(Solution::contains_duplicate(vec![
        -1_000_000_000,
        1_000_000_000,
        -1_000_000_000
    ]));
}
