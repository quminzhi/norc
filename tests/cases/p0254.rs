struct Solution;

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
