struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, target: i32, expected: Vec<i32>) {
    let mut indices = Solution::two_sum(nums, target);
    indices.sort_unstable();
    assert_eq!(indices, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn pair_in_any_position() {
    check(vec![2, 7, 11, 15], 9, vec![0, 1]);
    check(vec![3, 2, 4], 6, vec![1, 2]);
    check(vec![5, 2, -1, 8], 13, vec![0, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn equal_values_need_two_indices() {
    check(vec![3, 3], 6, vec![0, 1]);
    check(vec![0, 5, 0], 0, vec![0, 2]);
    check(vec![4, 1, 7], 8, vec![1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn negative_and_large_values() {
    check(vec![-4, -9, 10, 7], -2, vec![1, 3]);
    check(vec![-1_000_000_000, 4, 1_000_000_000], 0, vec![0, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn repeated_decoys_and_a_lonely_half_target() {
    check(vec![5, 1, 1, 8, 2], 10, vec![3, 4]);
    check(vec![0, -3, 5, 5, 3], 0, vec![1, 4]);
    check(vec![1, 4, 1, 1, 9], 13, vec![1, 4]);
    check(
        vec![-500_000_000, 0, -1_000_000_000],
        -1_000_000_000,
        vec![1, 2],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn only_the_last_element_completes_the_pair() {
    for len in [2, 11, 257, 10_000] {
        let mut nums = vec![6; len];
        nums[len / 2 - 1] = -9;
        nums[len - 1] = 4;
        check(nums, -5, vec![(len / 2 - 1) as i32, (len - 1) as i32]);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn unique_pairs_in_all_short_arrays() {
    // Enumerate four entries from -2 through 2, including repeated values.
    for mut code in 0..5_i32.pow(4) {
        let nums: [i32; 4] = std::array::from_fn(|_| {
            let value = code % 5 - 2;
            code /= 5;
            value
        });
        for target in -4..=4 {
            let mut matches = Vec::new();
            for i in 0..nums.len() {
                for j in i + 1..nums.len() {
                    if nums[i] + nums[j] == target {
                        matches.push([i as i32, j as i32]);
                    }
                }
            }
            if let [expected] = matches.as_slice() {
                let mut actual = Solution::two_sum(nums.to_vec(), target);
                actual.sort_unstable();
                assert_eq!(actual, *expected, "nums={nums:?}, target={target}");
            }
        }
    }
}
