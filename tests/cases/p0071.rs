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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0071")]
fn only_complete_dot_components_have_special_meaning() {
    for (path, expected) in [
        ("/..hidden/.../../.profile", "/..hidden/.profile"),
        ("/...././.../..", "/...."),
        ("/a..b/...c/d.e/../f", "/a..b/...c/f"),
        ("/a_b/.._/_.//", "/a_b/.._/_."),
    ] {
        assert_eq!(Solution::simplify_path(path.into()), expected, "{path}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0071")]
fn repeated_ascents_and_reentry_from_root() {
    for (path, expected) in [
        ("////", "/"),
        ("/a/a/../a/..", "/a"),
        ("/x//y/../../../Z//z/./", "/Z/z"),
        ("/a/../a/../a/../..", "/"),
    ] {
        assert_eq!(Solution::simplify_path(path.into()), expected);
    }
    let deep = format!("{}{}/last", "/x".repeat(500), "/..".repeat(500));
    assert_eq!(Solution::simplify_path(deep), "/last");
}
