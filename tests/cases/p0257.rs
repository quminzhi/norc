struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(root: Tree, mut expected: Vec<String>) {
    let mut actual = Solution::binary_tree_paths(root);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0257")]
fn branches() {
    check(
        tree![1, 2, 3, null, 5],
        vec!["1->2->5".to_owned(), "1->3".to_owned()],
    );
    check(tree![2, 2, 2], vec!["2->2".to_owned(), "2->2".to_owned()]);
    check(
        tree![1, 2, 3, 4, 5],
        vec![
            "1->2->4".to_owned(),
            "1->2->5".to_owned(),
            "1->3".to_owned(),
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0257")]
fn one_path() {
    check(tree![-9], vec!["-9".to_owned()]);
    check(tree![2, null, -3, 4], vec!["2->-3->4".to_owned()]);
}
