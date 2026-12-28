struct Solution;

fn check(nums: Vec<i32>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::subsets_with_dup(nums);
    for subset in &mut actual {
        subset.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0090")]
fn repetitions_in_any_position() {
    check(
        vec![2, 1, 2],
        vec![
            vec![],
            vec![1],
            vec![2],
            vec![1, 2],
            vec![2, 2],
            vec![1, 2, 2],
        ],
    );
    check(
        vec![-1, 0, -1],
        vec![
            vec![],
            vec![-1],
            vec![0],
            vec![-1, 0],
            vec![-1, -1],
            vec![-1, -1, 0],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0090")]
fn one_distinct_value() {
    check(vec![0], vec![vec![], vec![0]]);
    check(vec![5; 3], vec![vec![], vec![5], vec![5, 5], vec![5, 5, 5]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0090")]
fn no_duplicates() {
    check(vec![2, -1], vec![vec![], vec![-1], vec![2], vec![-1, 2]]);
}
