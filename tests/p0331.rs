// 331. Verify Preorder Serialization of a Binary Tree (Medium)
// https://leetcode.com/problems/verify-preorder-serialization-of-a-binary-tree/
//
// A comma-separated preorder traversal uses a decimal integer for each binary tree node and
// '#' for each null link. Each non-null node must be followed by its complete left and right
// subtrees. Return whether the entire input describes exactly one tree without constructing
// it. Tokens are well formed.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_valid_serialization(preorder: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0331.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0331")]
fn complete_trees() {
    assert!(Solution::is_valid_serialization("#".to_owned()));
    assert!(Solution::is_valid_serialization("9,#,#".to_owned()));
    assert!(Solution::is_valid_serialization(
        "9,3,4,#,#,1,#,#,2,#,6,#,#".to_owned()
    ));
    assert!(Solution::is_valid_serialization("12,#,34,#,#".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0331")]
fn missing_or_surplus_tokens() {
    assert!(!Solution::is_valid_serialization("1,#".to_owned()));
    assert!(!Solution::is_valid_serialization("9,#,#,1".to_owned()));
    assert!(!Solution::is_valid_serialization("#,#".to_owned()));
    assert!(!Solution::is_valid_serialization("1,2,#,#".to_owned()));
}
