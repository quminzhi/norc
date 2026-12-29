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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0388")]
fn ascending_back_to_a_shorter_parent_discards_old_prefixes() {
    for (tree, longest) in [
        ("a\n\tb\n\t\tc\n\t\t\tx.y\n\td\n\t\tz.k", "a/b/c/x.y"),
        (
            "root\n\tverylongdirectory\n\t\tsub\n\ta\n\t\tf.x",
            "root/a/f.x",
        ),
        ("x\n\ty\n\t\tf.z\nmuchlonger.txt", "muchlonger.txt"),
        (
            "a\n\tb\n\t\ts\n\t\t\tc.d\n\tfile.another.ext",
            "a/file.another.ext",
        ),
        ("empty\n\tsub\nroot\n\ta b.c d", "root/a b.c d"),
    ] {
        assert_eq!(
            Solution::length_longest_path(tree.into()),
            longest.len() as i32,
            "{tree:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0388")]
fn deep_path_counts_slashes_but_not_indentation() {
    for depth in [1, 2, 5, 20, 100] {
        let mut tree = String::new();
        for level in 0..depth {
            tree.push_str(&format!("{}abc\n", "\t".repeat(level)));
        }
        tree.push_str(&format!("{}x.y", "\t".repeat(depth)));
        assert_eq!(Solution::length_longest_path(tree), (depth * 4 + 3) as i32);
    }
}
