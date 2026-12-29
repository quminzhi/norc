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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0311")]
fn outer_products_and_identity() {
    let left = vec![vec![0], vec![-3], vec![2], vec![0]];
    let right = vec![vec![4, 0, -5]];
    assert_eq!(
        Solution::multiply(left, right),
        vec![
            vec![0, 0, 0],
            vec![-12, 0, 15],
            vec![8, 0, -10],
            vec![0, 0, 0]
        ]
    );
    let identity = vec![vec![1, 0, 0], vec![0, 1, 0], vec![0, 0, 1]];
    let square = vec![vec![0, 0, 3], vec![0, 0, 0], vec![-6, 5, 0]];
    assert_eq!(Solution::multiply(identity.clone(), square.clone()), square);
    assert_eq!(Solution::multiply(square.clone(), identity), square);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0311")]
fn matching_and_disjoint_sparse_coordinates() {
    for k in [1, 2, 7, 31, 200] {
        let mut left = vec![vec![0; k]; 2];
        let mut right = vec![vec![0; 3]; k];
        left[0][k - 1] = 100;
        left[1][0] = -100;
        right[k - 1][1] = -100;
        right[0][2] = 100;
        let expected = if k == 1 {
            vec![vec![0, -10000, 10000], vec![0, 10000, -10000]]
        } else {
            vec![vec![0, -10000, 0], vec![0, 0, -10000]]
        };
        assert_eq!(Solution::multiply(left, right), expected);
    }
}
