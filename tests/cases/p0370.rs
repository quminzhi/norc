struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0370")]
fn overlapping_updates() {
    assert_eq!(
        Solution::get_modified_array(5, vec![vec![1, 3, 2], vec![2, 4, 3], vec![0, 2, -2]]),
        vec![-2, 0, 3, 5, 3]
    );
    assert_eq!(
        Solution::get_modified_array(3, vec![vec![0, 2, 2], vec![0, 2, -2]]),
        vec![0, 0, 0]
    );
    assert_eq!(
        Solution::get_modified_array(4, vec![vec![0, 3, -4], vec![1, 2, 7]]),
        vec![-4, 3, 3, -4]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0370")]
fn endpoints_and_singletons() {
    assert_eq!(
        Solution::get_modified_array(1, vec![vec![0, 0, 4]]),
        vec![4]
    );
    assert_eq!(Solution::get_modified_array(4, vec![]), vec![0, 0, 0, 0]);
    assert_eq!(
        Solution::get_modified_array(5, vec![vec![0, 0, 7], vec![4, 4, 9]]),
        vec![7, 0, 0, 0, 9]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0370")]
fn adjacent_and_nested_ranges_with_negative_deltas() {
    for (updates, expected) in [
        (vec![vec![0, 1, 1], vec![2, 3, 3]], vec![1, 1, 3, 3]),
        (
            vec![vec![1, 2, -2], vec![1, 2, -2], vec![2, 2, 6]],
            vec![0, -4, 2, 0],
        ),
        (
            vec![vec![0, 3, -10], vec![0, 0, 1], vec![3, 3, 2]],
            vec![-9, -10, -10, -8],
        ),
    ] {
        assert_eq!(Solution::get_modified_array(4, updates), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0370")]
fn apply_every_subrange_directly_in_both_orders() {
    for n in 1..=12 {
        let mut expected = vec![0; n];
        let mut updates = vec![];
        for start in 0..n {
            for end in start..n {
                let delta = 2 * start as i32 - end as i32 + 1;
                updates.push(vec![start as i32, end as i32, delta]);
                for cell in &mut expected[start..=end] {
                    *cell += delta;
                }
            }
        }
        assert_eq!(
            Solution::get_modified_array(n as i32, updates.clone()),
            expected
        );
        updates.reverse();
        assert_eq!(Solution::get_modified_array(n as i32, updates), expected);
    }
}
