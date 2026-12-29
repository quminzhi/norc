struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(root: Tree, p: i32, q: i32, expected: i32) {
    assert_lca(root, p, q, expected, Solution::lowest_common_ancestor);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0236")]
fn not_a_search_tree() {
    check(tree![3, 5, 1, 6, 2, 0, 8, null, null, 7, 4], 5, 1, 3);
    check(tree![3, 5, 1, 6, 2, 0, 8, null, null, 7, 4], 5, 4, 5);
    check(tree![3, 5, 1, 6, 2, 0, 8, null, null, 7, 4], 7, 4, 2);
    check(tree![3, 5, 1, 6, 2, 0, 8, null, null, 7, 4], 6, 4, 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0236")]
fn ancestor_paths() {
    check(tree![1, 2], 1, 2, 1);
    check(tree![-1, null, 4, 0], 0, 4, 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0236")]
fn maximum_height_tree() {
    check(right_chain(100_000), 99_997, 99_999, 99_997);
    check(right_chain(100_000), 0, 99_999, 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0236")]
fn deep_sibling_of_the_answer() {
    let root = tree![99_997, null, 99_998, null, 99_999];
    root.as_ref().unwrap().borrow_mut().left = right_chain(99_997);
    check(root, 99_998, 99_999, 99_998);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0236")]
fn positions_determine_the_answer_even_when_key_order_misleads() {
    for (a, b, answer) in [(-9, 6, 8), (-9, 4, 8), (6, 2, 6), (8, -3, 0), (2, 4, 6)] {
        check(
            tree![0, 8, -3, -9, 6, null, null, null, null, 2, 4],
            a,
            b,
            answer,
        );
        check(
            tree![0, 8, -3, -9, 6, null, null, null, null, 2, 4],
            b,
            a,
            answer,
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0236")]
fn zigzag_chain_with_ancestor_at_either_endpoint() {
    for (a, b, answer) in [(1, 5, 1), (3, 5, 3), (5, 4, 4), (2, 4, 2), (5, 2, 2)] {
        check(tree![1, null, 2, 3, null, null, 4, 5], a, b, answer);
    }
}
