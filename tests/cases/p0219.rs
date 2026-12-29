struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0219")]
fn exact_distance() {
    assert!(Solution::contains_nearby_duplicate(vec![1, 2, 3, 1], 3));
    assert!(!Solution::contains_nearby_duplicate(vec![1, 2, 3, 1], 2));
    assert!(!Solution::contains_nearby_duplicate(
        vec![1, 2, 3, 1, 2, 3],
        2
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0219")]
fn nearby_and_overlapping() {
    assert!(Solution::contains_nearby_duplicate(vec![1, 0, 1, 1], 1));
    assert!(!Solution::contains_nearby_duplicate(vec![3, 3], 0));
    assert!(Solution::contains_nearby_duplicate(vec![-3, 2, -3], 9));
    assert!(!Solution::contains_nearby_duplicate(vec![1], 2));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0219")]
fn update_the_most_recent_index_after_an_old_match_expires() {
    let nums = [-5, 1, 2, 3, -5, 4, -5];
    for k in 0..=7 {
        assert_eq!(
            Solution::contains_nearby_duplicate(nums.to_vec(), k),
            k >= 2,
            "k={k}"
        );
    }
    assert!(!Solution::contains_nearby_duplicate(vec![1, -1, 0], 100000));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0219")]
fn compare_against_all_pairs_on_short_inputs() {
    for mut code in 0..243 {
        let nums: Vec<_> = (0..5)
            .map(|_| {
                let x = code % 3 - 1;
                code /= 3;
                x
            })
            .collect();
        for k in 0..=5 {
            let expected = (0..nums.len())
                .any(|i| ((i + 1)..nums.len()).any(|j| j - i <= k && nums[i] == nums[j]));
            assert_eq!(
                Solution::contains_nearby_duplicate(nums.clone(), k as i32),
                expected,
                "{nums:?}, k={k}"
            );
        }
    }
}
