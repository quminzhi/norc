struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0311")]
fn rectangular_products() {
    assert_eq!(
        Solution::multiply(
            vec![vec![1, 0, 0], vec![-1, 0, 3]],
            vec![vec![7, 0, 0], vec![0, 0, 0], vec![0, 0, 1]]
        ),
        vec![vec![7, 0, 0], vec![-7, 0, 3]]
    );
    assert_eq!(
        Solution::multiply(
            vec![vec![1, 2, 0], vec![0, 3, 4]],
            vec![vec![2, 0], vec![0, 3], vec![-1, 1]]
        ),
        vec![vec![2, 6], vec![-4, 13]]
    );
    assert_eq!(
        Solution::multiply(vec![vec![1, 0, -1]], vec![vec![2], vec![9], vec![2]]),
        vec![vec![0]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0311")]
fn zeros_and_signs() {
    assert_eq!(
        Solution::multiply(vec![vec![0]], vec![vec![1]]),
        vec![vec![0]]
    );
    assert_eq!(
        Solution::multiply(vec![vec![-2]], vec![vec![4, 0, -3]]),
        vec![vec![-8, 0, 6]]
    );
    assert_eq!(
        Solution::multiply(vec![vec![0], vec![0]], vec![vec![0, 1]]),
        vec![vec![0, 0], vec![0, 0]]
    );
}
