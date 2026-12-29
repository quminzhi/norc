struct Solution;

#[track_caller]
fn check(intervals: Vec<Vec<i32>>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::merge(intervals);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0056")]
fn examples() {
    check(
        vec![vec![1, 3], vec![2, 6], vec![8, 10], vec![15, 18]],
        vec![vec![1, 6], vec![8, 10], vec![15, 18]],
    );
    check(vec![vec![1, 4], vec![4, 5]], vec![vec![1, 5]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0056")]
fn unsorted_and_transitive() {
    check(
        vec![vec![5, 7], vec![1, 2], vec![6, 9], vec![2, 5]],
        vec![vec![1, 9]],
    );
    check(
        vec![vec![5, 8], vec![0, 2], vec![3, 4]],
        vec![vec![0, 2], vec![3, 4], vec![5, 8]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0056")]
fn contained_and_zero_width() {
    check(vec![vec![3, 3]], vec![vec![3, 3]]);
    check(
        vec![vec![2, 2], vec![1, 4], vec![1, 4], vec![3, 4]],
        vec![vec![1, 4]],
    );
    check(vec![vec![0, 0], vec![1, 1]], vec![vec![0, 0], vec![1, 1]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0056")]
fn same_start_or_end_and_degenerate_bridges() {
    check(vec![vec![2, 6], vec![2, 2], vec![2, 4]], vec![vec![2, 6]]);
    check(vec![vec![5, 7], vec![1, 7], vec![7, 9]], vec![vec![1, 9]]);
    check(vec![vec![0, 0], vec![0, 0]], vec![vec![0, 0]]);
    check(
        vec![vec![0, 4], vec![4, 4], vec![5, 9], vec![10, 10]],
        vec![vec![0, 4], vec![5, 9], vec![10, 10]],
    );
    check(
        vec![vec![0, 0], vec![10_000, 10_000], vec![0, 10_000]],
        vec![vec![0, 10_000]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0056")]
fn every_order_of_three_small_intervals_matches_half_step_coverage() {
    let candidates = [(0, 0), (0, 1), (0, 3), (1, 3), (2, 2), (3, 4), (4, 4)];
    for &a in &candidates {
        for &b in &candidates {
            for &c in &candidates {
                let input = [a, b, c];
                let merged = Solution::merge(input.iter().map(|&(x, y)| vec![x, y]).collect());
                assert!(merged
                    .iter()
                    .all(|v| v.len() == 2 && v[0] <= v[1] && v[0] >= 0 && v[1] <= 4));
                // Test each integer and midpoint to distinguish [0,1],[2,3] from [0,3].
                for point in 0..=8 {
                    let covered = input.iter().any(|&(x, y)| (2 * x..=2 * y).contains(&point));
                    let count = merged
                        .iter()
                        .filter(|v| (2 * v[0]..=2 * v[1]).contains(&point))
                        .count();
                    assert_eq!(count, usize::from(covered), "{input:?} at {point}/2");
                }
            }
        }
    }
}
