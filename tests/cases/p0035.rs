struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0035")]
fn present_at_boundary_or_inside() {
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 5), 2);
    assert_eq!(Solution::search_insert(vec![-5, 0, 1], -5), 0);
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 6), 3);
    assert_eq!(Solution::search_insert(vec![2], 2), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0035")]
fn insert_before_between_or_after() {
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 2), 1);
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 7), 4);
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 0), 0);
    assert_eq!(Solution::search_insert(vec![-3, -1, 1], -2), 1);
    assert_eq!(Solution::search_insert(vec![2], 3), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0035")]
fn all_gaps_in_signed_sequences() {
    for len in 1..=12 {
        let nums: Vec<_> = (0..len).map(|i| i * 3 - 12).collect();
        for target in -13..=24 {
            let expected = nums.iter().filter(|&&x| x < target).count();
            assert_eq!(
                Solution::search_insert(nums.clone(), target),
                expected as i32,
                "{nums:?}, {target}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0035")]
fn insertion_into_a_maximum_length_array() {
    let nums: Vec<_> = (-5000..5000).map(|i| 2 * i).collect();
    for (target, pos) in [
        (-10_000, 0),
        (-9999, 1),
        (-1, 5000),
        (0, 5000),
        (1, 5001),
        (9998, 9999),
        (10_000, 10_000),
    ] {
        assert_eq!(Solution::search_insert(nums.clone(), target), pos);
    }
}
