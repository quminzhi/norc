struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0103")]
fn sparse_levels() {
    assert_eq!(
        Solution::zigzag_level_order(tree![3, 9, 20, null, null, 15, 7]),
        vec![vec![3], vec![20, 9], vec![15, 7]]
    );
    assert_eq!(
        Solution::zigzag_level_order(tree![1, 2, 3, null, 5, null, 4, 6]),
        vec![vec![1], vec![3, 2], vec![5, 4], vec![6]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0103")]
fn four_levels_and_duplicate_values() {
    assert_eq!(
        Solution::zigzag_level_order(tree![1, 2, 3, 4, null, 5, 6, 7, 8, null, 9]),
        vec![vec![1], vec![3, 2], vec![4, 5, 6], vec![9, 8, 7]]
    );
    assert_eq!(
        Solution::zigzag_level_order(tree![0, -1, -1]),
        vec![vec![0], vec![-1, -1]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0103")]
fn empty_and_singleton() {
    assert_eq!(Solution::zigzag_level_order(None), Vec::<Vec<i32>>::new());
    assert_eq!(Solution::zigzag_level_order(tree![4]), vec![vec![4]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0103")]
fn full_levels_follow_their_binary_heap_ranges() {
    for height in 3..=9 {
        let input: Vec<_> = (1..1 << height).map(Some).collect();
        let mut expected = Vec::new();
        for depth in 0..height {
            let mut row: Vec<_> = (1 << depth..1 << (depth + 1)).collect();
            if depth % 2 == 1 {
                row.reverse();
            }
            expected.push(row);
        }
        assert_eq!(
            Solution::zigzag_level_order(tree_support::tree(&input)),
            expected,
            "height={height}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0103")]
fn single_child_before_a_fork_with_gaps() {
    let root = tree![7, null, 6, 4, 5, null, 9, 8, 2, -2, null, null, 1, null, -1];
    let expected = vec![vec![7], vec![6], vec![4, 5], vec![2, 8, 9], vec![-2, 1, -1]];
    assert_eq!(Solution::zigzag_level_order(root), expected);
}
