struct Solution;

#[track_caller]
fn check(a: Vec<i32>, b: Vec<i32>, mut expected: Vec<i32>) {
    let mut actual = Solution::intersect(a, b);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0350")]
fn match_copies_once() {
    check(vec![1, 2, 2, 1], vec![2, 2], vec![2, 2]);
    check(vec![4, 9, 5], vec![9, 4, 9, 8, 4], vec![4, 9]);
    check(vec![0, 0, 0, 1], vec![1, 1, 0, 0], vec![0, 0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0350")]
fn asymmetric_lengths_or_absent() {
    check(vec![2], vec![1, 2, 2], vec![2]);
    check(vec![2, 2, 1], vec![2], vec![2]);
    check(vec![1], vec![3], vec![]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0350")]
fn frequency_limits_are_per_key() {
    check(
        vec![2, 1, 1, 2, 0, 1],
        vec![2, 2, 2, 1, 0, 0],
        vec![1, 2, 2, 0],
    );
    check(
        vec![1000, 0, 1000],
        vec![0, 1000, 0, 1000, 1000],
        vec![0, 1000, 1000],
    );
    check(vec![4; 999], vec![4; 1000], vec![4; 999]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0350")]
fn removing_matches_in_small_unsorted_arrays() {
    // Each match consumes one position in the other input.
    for a in 0..27 {
        for b in 0..27 {
            let digits = |x: i32| vec![x % 3, x / 3 % 3, x / 9];
            let left = digits(a);
            let right = digits(b);
            let mut spare = right.clone();
            let mut expected = Vec::new();
            for x in &left {
                if let Some(pos) = spare.iter().position(|y| y == x) {
                    expected.push(spare.remove(pos));
                }
            }
            check(left, right, expected);
        }
    }
}
