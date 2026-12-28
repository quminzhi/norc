struct Solution;

fn check(s: &str, expected: &[&[&str]]) {
    let mut got = Solution::partition(s.into());
    let mut want: Vec<Vec<String>> = expected
        .iter()
        .map(|row| row.iter().map(|s| s.to_string()).collect())
        .collect();
    got.sort();
    want.sort();
    assert_eq!(got, want, "input: {s}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0131")]
fn keep_piece_order() {
    check("aab", &[&["a", "a", "b"], &["aa", "b"]]);
    check("abc", &[&["a", "b", "c"]]);
    check("z", &[&["z"]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0131")]
fn nested_and_overlapping_palindromes() {
    check(
        "abba",
        &[&["a", "b", "b", "a"], &["a", "bb", "a"], &["abba"]],
    );
    check(
        "abab",
        &[&["a", "b", "a", "b"], &["aba", "b"], &["a", "bab"]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0131")]
fn repeated_letters_allow_distinct_cuts() {
    check(
        "aaa",
        &[&["a", "a", "a"], &["aa", "a"], &["a", "aa"], &["aaa"]],
    );
    check(
        "aabb",
        &[
            &["a", "a", "b", "b"],
            &["aa", "b", "b"],
            &["a", "a", "bb"],
            &["aa", "bb"],
        ],
    );
}
