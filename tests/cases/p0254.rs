struct Solution;

#[track_caller]
fn check(n: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::get_factors(n);
    for row in actual.iter_mut().chain(expected.iter_mut()) {
        row.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0254")]
fn primes_and_one() {
    check(1, vec![]);
    check(2, vec![]);
    check(37, vec![]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0254")]
fn composite_numbers() {
    check(12, vec![vec![2, 6], vec![2, 2, 3], vec![3, 4]]);
    check(
        16,
        vec![vec![2, 8], vec![2, 2, 4], vec![2, 2, 2, 2], vec![4, 4]],
    );
    check(
        81,
        vec![vec![3, 27], vec![3, 3, 9], vec![3, 3, 3, 3], vec![9, 9]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0254")]
fn square_roots_and_semiprimes() {
    for (x, y) in [(2, 2), (3, 3), (5, 7), (11, 11), (97, 101), (1009, 1009)] {
        check(x * y, vec![vec![x, y]]);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0254")]
fn prime_power_and_three_different_primes() {
    check(8, vec![vec![2, 4], vec![2, 2, 2]]);
    check(27, vec![vec![3, 9], vec![3, 3, 3]]);
    check(
        30,
        vec![vec![2, 15], vec![3, 10], vec![5, 6], vec![2, 3, 5]],
    );
    check(
        36,
        vec![
            vec![2, 18],
            vec![3, 12],
            vec![4, 9],
            vec![6, 6],
            vec![2, 2, 9],
            vec![2, 3, 6],
            vec![3, 3, 4],
            vec![2, 2, 3, 3],
        ],
    );
}
