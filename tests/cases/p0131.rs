struct Solution;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0131")]
fn independent_prefix_and_suffix_choices() {
    check(
        "xyzyxa",
        &[
            &["x", "y", "z", "y", "x", "a"],
            &["x", "yzy", "x", "a"],
            &["xyzyx", "a"],
        ],
    );
    check(
        "baacdd",
        &[
            &["b", "a", "a", "c", "d", "d"],
            &["b", "aa", "c", "d", "d"],
            &["b", "a", "a", "c", "dd"],
            &["b", "aa", "c", "dd"],
        ],
    );
    check(
        "abcdefghijklmnop",
        &[&[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p",
        ]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0131")]
fn binary_strings_match_every_possible_set_of_cuts() {
    // Bit i selects a cut immediately after byte i.
    for n in 4..=6 {
        for letters in 0..1 << n {
            let s: String = (0..n)
                .map(|i| if letters & (1 << i) == 0 { 'a' } else { 'b' })
                .collect();
            let mut expected = Vec::new();
            for mask in 0..1 << (n - 1) {
                let mut start = 0;
                let mut parts = Vec::new();
                for end in 1..=n {
                    if end == n || mask & (1 << (end - 1)) != 0 {
                        parts.push(&s[start..end]);
                        start = end;
                    }
                }
                if parts.iter().all(|p| p.bytes().eq(p.bytes().rev())) {
                    expected.push(parts);
                }
            }
            check(&s, &expected.iter().map(Vec::as_slice).collect::<Vec<_>>());
        }
    }
}
