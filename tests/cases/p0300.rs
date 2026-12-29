struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0300")]
fn noncontiguous() {
    assert_eq!(Solution::length_of_lis(vec![10, 9, 2, 5, 3, 7, 101, 18]), 4);
    assert_eq!(Solution::length_of_lis(vec![0, 1, 0, 3, 2, 3]), 4);
    assert_eq!(Solution::length_of_lis(vec![-3, 4, -2, 2, 1, 9]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0300")]
fn ties_and_monotonicity() {
    assert_eq!(Solution::length_of_lis(vec![1]), 1);
    assert_eq!(Solution::length_of_lis(vec![7, 7, 7]), 1);
    assert_eq!(Solution::length_of_lis(vec![4, 3, 2, 1]), 1);
    assert_eq!(Solution::length_of_lis(vec![-1, 0, 1, 2]), 4);
    assert_eq!(Solution::length_of_lis(vec![1, 1, 2, 2, 3, 3]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0300")]
fn replacements_do_not_reorder_the_input() {
    for (nums, expected) in [
        (vec![8, 1, 6, 2, 5, 3, 4], 4),
        (vec![3, 4, -1, 0, 6, 2, 3], 4),
        (vec![5, 5, 2, 2, 4, 4, 3, 3], 2),
        (vec![10000, -10000, 0, -1, 10000], 3),
        (vec![1, 10, 2, 9, 3, 8, 4, 7], 5),
    ] {
        assert_eq!(Solution::length_of_lis(nums), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0300")]
fn every_subsequence_of_small_ternary_inputs() {
    for mut code in 0..3_i32.pow(6) {
        let mut nums = [0; 6];
        for value in &mut nums {
            *value = code % 3 - 1;
            code /= 3;
        }
        let mut longest = 0;
        for mask in 1..64 {
            let selected: Vec<_> = (0..6)
                .filter(|&i| mask & (1 << i) != 0)
                .map(|i| nums[i])
                .collect();
            if selected.windows(2).all(|pair| pair[0] < pair[1]) {
                longest = longest.max(selected.len());
            }
        }
        assert_eq!(
            Solution::length_of_lis(nums.to_vec()),
            longest as i32,
            "{nums:?}"
        );
    }
}
