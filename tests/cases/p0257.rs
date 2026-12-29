struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0257")]
fn negative_and_multi_digit_labels_across_branches() {
    check(
        tree![-100, 10, -10, null, 0, 20],
        vec!["-100->10->0".into(), "-100->-10->20".into()],
    );
    check(
        tree![10, -9, 1, 0, 1, null, 100],
        vec!["10->-9->0".into(), "10->-9->1".into(), "10->1->100".into()],
    );
    check(tree![-1, -1, -1, 2, 2, 2, 2], vec!["-1->-1->2".into(); 4]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0257")]
fn a_long_single_path_has_no_trailing_separator() {
    for n in [2, 10, 11, 100] {
        let values: Vec<_> = (0..n).map(|i| i.to_string()).collect();
        check(right_chain(n), vec![values.join("->")]);
    }
}
