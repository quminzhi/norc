struct Solution;

#[track_caller]
fn check(a: Vec<i32>, b: Vec<i32>, mut expected: Vec<i32>) {
    let mut actual = Solution::intersection(a, b);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0349")]
fn duplicates_and_order() {
    check(vec![1, 2, 2, 1], vec![2, 2], vec![2]);
    check(vec![4, 9, 5], vec![9, 4, 9, 8, 4], vec![4, 9]);
    check(vec![0, 0, 1], vec![1, 1, 0], vec![0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0349")]
fn disjoint_and_singleton() {
    check(vec![1], vec![2], vec![]);
    check(vec![9], vec![9], vec![9]);
    check(vec![1, 4], vec![2, 3], vec![]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0349")]
fn repeated_extreme_values_only_appear_once() {
    check(vec![0; 1000], vec![0; 999], vec![0]);
    check(
        vec![0, 1000, 0, 500, 500],
        vec![1000, 0, 1000, 1],
        vec![0, 1000],
    );
    check(vec![999, 0, 500, 0], vec![1000, 1000, 1], vec![]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0349")]
fn all_nonempty_subsets_of_four_values() {
    for a in 1..16 {
        for b in 1..16 {
            let values = |mask: i32| {
                (0..4)
                    .filter(|i| mask & (1 << i) != 0)
                    .collect::<Vec<i32>>()
            };
            let mut left = values(a);
            left.extend(values(a));
            let mut right = values(b);
            right.reverse();
            check(left, right, values(a & b));
        }
    }
}
