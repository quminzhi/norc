struct Solution;

#[track_caller]
fn check(n: i32, k: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combine(n, k);
    for group in actual.iter_mut().chain(expected.iter_mut()) {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0077")]
fn ordinary_combinations() {
    check(
        4,
        2,
        vec![
            vec![1, 2],
            vec![1, 3],
            vec![1, 4],
            vec![2, 3],
            vec![2, 4],
            vec![3, 4],
        ],
    );
    check(
        5,
        3,
        vec![
            vec![1, 2, 3],
            vec![1, 2, 4],
            vec![1, 2, 5],
            vec![1, 3, 4],
            vec![1, 3, 5],
            vec![1, 4, 5],
            vec![2, 3, 4],
            vec![2, 3, 5],
            vec![2, 4, 5],
            vec![3, 4, 5],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0077")]
fn choose_one() {
    check(1, 1, vec![vec![1]]);
    check(3, 1, vec![vec![1], vec![2], vec![3]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0077")]
fn choose_all_or_all_but_one() {
    check(4, 4, vec![vec![1, 2, 3, 4]]);
    check(
        5,
        4,
        vec![
            vec![1, 2, 3, 4],
            vec![1, 2, 3, 5],
            vec![1, 2, 4, 5],
            vec![1, 3, 4, 5],
            vec![2, 3, 4, 5],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0077")]
fn small_combinations_agree_with_fixed_weight_bit_masks() {
    for n in 6..=9 {
        for k in 2..n {
            let expected = (0..1_u32 << n)
                .filter(|mask| mask.count_ones() == k as u32)
                .map(|mask| (1..=n).filter(|i| mask & (1 << (i - 1)) != 0).collect())
                .collect();
            check(n, k, expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0077")]
fn maximum_domain_includes_both_endpoints() {
    check(20, 1, (1..=20).map(|i| vec![i]).collect());
    check(
        20,
        19,
        (1..=20)
            .map(|skip| (1..=20).filter(|&i| i != skip).collect())
            .collect(),
    );
    check(20, 20, vec![(1..=20).collect()]);
}
