// 71. Simplify Path (Medium)
// https://leetcode.com/problems/simplify-path/
//
// Normalize an absolute Unix path. Consecutive slashes are one separator. Ignore components
// equal to '.' and move up one level for '..', staying at root if necessary. Every other
// name, even '...', is literal. Use one leading slash and no trailing slash except for the
// root itself.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn simplify_path(path: String) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0071.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0071")]
fn examples() {
    assert_eq!(Solution::simplify_path("/home/".to_owned()), "/home");
    assert_eq!(
        Solution::simplify_path("/home//foo/".to_owned()),
        "/home/foo"
    );
    assert_eq!(
        Solution::simplify_path("/home/user/Documents/../Pictures".to_owned()),
        "/home/user/Pictures"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0071")]
fn cannot_move_above_root() {
    assert_eq!(Solution::simplify_path("/".to_owned()), "/");
    assert_eq!(Solution::simplify_path("///.././../".to_owned()), "/");
    assert_eq!(Solution::simplify_path("/../../a/../b".to_owned()), "/b");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0071")]
fn dots_as_part_of_a_name() {
    assert_eq!(
        Solution::simplify_path("/.../a/../b/c/../d/./".to_owned()),
        "/.../b/d"
    );
    assert_eq!(
        Solution::simplify_path("/.x/..x/x../_a_".to_owned()),
        "/.x/..x/x../_a_"
    );
    assert_eq!(Solution::simplify_path("/a/./b/../../c/".to_owned()), "/c");
}
