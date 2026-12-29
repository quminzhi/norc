struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, target: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combination_sum(nums, target);
    for group in &mut actual {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0039")]
fn unlimited_reuse() {
    check(vec![2, 3, 6, 7], 7, vec![vec![2, 2, 3], vec![7]]);
    check(
        vec![2, 3, 5],
        8,
        vec![vec![2, 2, 2, 2], vec![2, 3, 3], vec![3, 5]],
    );
    check(vec![3], 9, vec![vec![3, 3, 3]]);
    check(vec![7, 3, 2], 6, vec![vec![2, 2, 2], vec![3, 3]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0039")]
fn no_match_or_exact_match() {
    check(vec![2], 1, vec![]);
    check(vec![4, 6], 7, vec![]);
    check(vec![40], 40, vec![vec![40]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0039")]
fn long_reuse_and_candidates_above_target() {
    check(vec![2], 40, vec![vec![2; 20]]);
    check(vec![40, 30, 39, 29], 1, vec![]);
    check(vec![40, 39, 20], 40, vec![vec![20, 20], vec![40]]);
    check((11..=40).collect(), 20, vec![vec![20]]);
    check(vec![11, 13, 7], 21, vec![vec![7, 7, 7]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0039")]
fn compare_unsorted_candidates_to_frequency_triples() {
    for target in 1..=40 {
        let mut expected = Vec::new();
        for twos in 0..=target / 2 {
            for fives in 0..=target / 5 {
                let rest = target - 2 * twos - 5 * fives;
                if rest >= 0 && rest % 7 == 0 {
                    expected.push(
                        [
                            vec![2; twos as usize],
                            vec![5; fives as usize],
                            vec![7; (rest / 7) as usize],
                        ]
                        .concat(),
                    );
                }
            }
        }
        check(vec![5, 7, 2], target, expected);
    }
}
