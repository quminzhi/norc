struct Solution;

fn check(mut matrix: Vec<Vec<i32>>, expected: Vec<Vec<i32>>) {
    Solution::rotate(&mut matrix);
    assert_eq!(matrix, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0048")]
fn odd_side_length() {
    check(vec![vec![1]], vec![vec![1]]);
    check(
        vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]],
        vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0048")]
fn even_side_length() {
    check(vec![vec![1, 2], vec![3, 4]], vec![vec![3, 1], vec![4, 2]]);
    check(
        vec![
            vec![5, 1, 9, 11],
            vec![2, 4, 8, 10],
            vec![13, 3, 6, 7],
            vec![15, 14, 12, 16],
        ],
        vec![
            vec![15, 13, 2, 5],
            vec![14, 3, 4, 1],
            vec![12, 6, 8, 9],
            vec![16, 7, 10, 11],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0048")]
fn repeated_and_negative_values() {
    check(
        vec![vec![-1, -1], vec![0, 2]],
        vec![vec![0, -1], vec![2, -1]],
    );
}
