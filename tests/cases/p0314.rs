struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0314")]
fn columns_and_equal_rows() {
    assert_eq!(
        Solution::vertical_order(tree![3, 9, 20, null, null, 15, 7]),
        vec![vec![9], vec![3, 15], vec![20], vec![7]]
    );
    assert_eq!(
        Solution::vertical_order(tree![1, 2, 3, 4, 9, 6, 7]),
        vec![vec![4], vec![2], vec![1, 9, 6], vec![3], vec![7]]
    );
    assert_eq!(
        Solution::vertical_order(tree![5, 5, 5, null, 5, 5]),
        vec![vec![5], vec![5, 5, 5], vec![5]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0314")]
fn small_and_skewed() {
    assert_eq!(Solution::vertical_order(None), Vec::<Vec<i32>>::new());
    assert_eq!(Solution::vertical_order(tree![8]), vec![vec![8]]);
    assert_eq!(
        Solution::vertical_order(tree![3, 2, null, 1]),
        vec![vec![1], vec![2], vec![3]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0314")]
fn three_way_ties_retain_horizontal_order() {
    assert_eq!(
        Solution::vertical_order(tree![0, 1, 2, 3, 4, 5, 6, 7, 9, 8, 13, -1, 12, -2, 14]),
        vec![
            vec![7],
            vec![3],
            vec![1, 9, 8, -1],
            vec![0, 4, 5],
            vec![2, 13, 12, -2],
            vec![6],
            vec![14]
        ]
    );
    assert_eq!(
        Solution::vertical_order(tree![4, 2, 3, null, 9, 1, null, 7, null, 6]),
        vec![vec![2, 7, 6], vec![4, 9, 1], vec![3]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0314")]
fn shallower_nodes_precede_left_branch_descendants() {
    assert_eq!(
        Solution::vertical_order(tree![1, 2, 3, null, 4, null, null, null, 5]),
        vec![vec![2], vec![1, 4], vec![3, 5]]
    );
    assert_eq!(
        Solution::vertical_order(tree![1, null, 2, 3, null, null, 4, 5]),
        vec![vec![1, 3, 5], vec![2, 4]]
    );
    assert_eq!(
        Solution::vertical_order(tree![-1, null, -2, null, -3, null, -4]),
        vec![vec![-1], vec![-2], vec![-3], vec![-4]]
    );
}
