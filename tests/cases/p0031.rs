struct Solution;

#[track_caller]
fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    Solution::next_permutation(&mut nums);
    assert_eq!(nums, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0031")]
fn successor_and_carry() {
    check(vec![1, 2, 3], vec![1, 3, 2]);
    check(vec![1, 3, 2], vec![2, 1, 3]);
    check(vec![1, 5, 4, 3, 2], vec![2, 1, 3, 4, 5]);
    check(vec![2, 3, 1, 3, 3], vec![2, 3, 3, 1, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0031")]
fn wrap_and_duplicates() {
    check(vec![3, 2, 1], vec![1, 2, 3]);
    check(vec![1, 1, 5], vec![1, 5, 1]);
    check(vec![2, 2, 1], vec![1, 2, 2]);
    check(vec![4, 4], vec![4, 4]);
    check(vec![7], vec![7]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0031")]
fn complete_cycle_of_three_distinct_values_and_a_duplicate() {
    let cycle = [
        [0, 0, 1, 2],
        [0, 0, 2, 1],
        [0, 1, 0, 2],
        [0, 1, 2, 0],
        [0, 2, 0, 1],
        [0, 2, 1, 0],
        [1, 0, 0, 2],
        [1, 0, 2, 0],
        [1, 2, 0, 0],
        [2, 0, 0, 1],
        [2, 0, 1, 0],
        [2, 1, 0, 0],
    ];
    for (i, p) in cycle.iter().enumerate() {
        check(p.to_vec(), cycle[(i + 1) % cycle.len()].to_vec());
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0031")]
fn maximum_length_suffixes() {
    let descending: Vec<_> = (1..=100).rev().collect();
    check(descending, (1..=100).collect());
    let mut nums = vec![100; 100];
    nums[0] = 0;
    let mut expected = vec![100; 100];
    expected[1] = 0;
    check(nums, expected);
    check(vec![0; 100], vec![0; 100]);
}
