struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::permute_unique(nums);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0047")]
fn duplicate_values() {
    check(
        vec![1, 1, 2],
        vec![vec![1, 1, 2], vec![1, 2, 1], vec![2, 1, 1]],
    );
    check(
        vec![2, 1, 2, 1],
        vec![
            vec![1, 1, 2, 2],
            vec![1, 2, 1, 2],
            vec![1, 2, 2, 1],
            vec![2, 1, 1, 2],
            vec![2, 1, 2, 1],
            vec![2, 2, 1, 1],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0047")]
fn only_one_arrangement() {
    check(vec![0], vec![vec![0]]);
    check(vec![-2, -2, -2], vec![vec![-2, -2, -2]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0047")]
fn mixed_signs_and_unique_values() {
    check(
        vec![0, -1, 0],
        vec![vec![-1, 0, 0], vec![0, -1, 0], vec![0, 0, -1]],
    );
    check(
        vec![3, 1, 2],
        vec![
            vec![1, 2, 3],
            vec![1, 3, 2],
            vec![2, 1, 3],
            vec![2, 3, 1],
            vec![3, 1, 2],
            vec![3, 2, 1],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0047")]
fn multiset_counts_and_membership() {
    for (mut nums, count) in [
        (vec![0; 8], 1),
        (vec![-10, 1, 1, 1, 1, 1, 1, 1], 8),
        (vec![2, 1, 2, 1, 2, 1, 2, 1], 70),
        (vec![-1, -1, 0, 0, 0, 1, 1, 1], 560),
        (vec![1, 2, 3, 1, 2, 3], 90),
    ] {
        let result = Solution::permute_unique(nums.clone());
        assert_eq!(result.len(), count);
        let unique: std::collections::BTreeSet<_> = result.iter().collect();
        assert_eq!(unique.len(), count);
        nums.sort_unstable();
        for mut word in result {
            word.sort_unstable();
            assert_eq!(word, nums);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0047")]
fn one_different_element_can_occupy_every_position() {
    for len in 2..=8 {
        let mut nums = vec![0; len];
        nums[len / 2] = 10;
        let expected = (0..len)
            .map(|i| {
                let mut word = vec![0; len];
                word[i] = 10;
                word
            })
            .collect();
        check(nums, expected);
    }
}
