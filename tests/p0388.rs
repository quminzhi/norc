// 388. Longest Absolute File Path (Medium)
// https://leetcode.com/problems/longest-absolute-file-path/
//
// The input lists files and directories one per line in preorder. Leading tabs specify depth.
// A dot identifies a file. Return the length of the longest absolute file path, joining its
// components with single slashes and no leading slash. Return zero if no files exist. All
// characters are ASCII.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn length_longest_path(input: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0388.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0388")]
fn no_file_or_at_root() {
    assert_eq!(
        Solution::length_longest_path("dir\n\tlong subdir".to_owned()),
        0
    );
    assert_eq!(Solution::length_longest_path("x.y".to_owned()), 3);
    assert_eq!(Solution::length_longest_path("dir\nfoo.bar".to_owned()), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0388")]
fn depth_and_siblings() {
    assert_eq!(
        Solution::length_longest_path("dir\n\tsubdir1\n\tsubdir2\n\t\tfile.ext".to_owned()),
        20
    );
    assert_eq!(
        Solution::length_longest_path("a\n\tb\n\t\tc.d\nx\n\tlong.txt".to_owned()),
        10
    );
    assert_eq!(Solution::length_longest_path("a b\n\tc d.x".to_owned()), 9);
}
