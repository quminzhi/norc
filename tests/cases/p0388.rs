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
