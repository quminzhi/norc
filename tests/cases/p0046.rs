struct Solution;

fn check(nums: Vec<i32>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::permute(nums);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0046")]
fn three_elements() {
    check(
        vec![1, 2, 3],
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
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0046")]
fn short_inputs() {
    check(vec![7], vec![vec![7]]);
    check(vec![0, 1], vec![vec![0, 1], vec![1, 0]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0046")]
fn unsorted_and_negative() {
    check(vec![2, -1], vec![vec![-1, 2], vec![2, -1]]);
    check(
        vec![0, 2, -3],
        vec![
            vec![-3, 0, 2],
            vec![-3, 2, 0],
            vec![0, -3, 2],
            vec![0, 2, -3],
            vec![2, -3, 0],
            vec![2, 0, -3],
        ],
    );
}
