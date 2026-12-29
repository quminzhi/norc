struct Solution;

#[track_caller]
fn check(words: Vec<String>, mut expected: Vec<Vec<String>>) {
    let mut actual = Solution::group_strings(words);
    for row in actual.iter_mut().chain(expected.iter_mut()) {
        row.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0249")]
fn wraparound_and_lengths() {
    check(
        vec![
            "abc".to_owned(),
            "bcd".to_owned(),
            "acef".to_owned(),
            "xyz".to_owned(),
            "az".to_owned(),
            "ba".to_owned(),
            "a".to_owned(),
            "z".to_owned(),
        ],
        vec![
            vec!["abc".to_owned(), "bcd".to_owned(), "xyz".to_owned()],
            vec!["acef".to_owned()],
            vec!["az".to_owned(), "ba".to_owned()],
            vec!["a".to_owned(), "z".to_owned()],
        ],
    );
    check(
        vec![
            "ab".to_owned(),
            "bc".to_owned(),
            "za".to_owned(),
            "zz".to_owned(),
        ],
        vec![
            vec!["ab".to_owned(), "bc".to_owned(), "za".to_owned()],
            vec!["zz".to_owned()],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0249")]
fn multiplicity() {
    check(vec!["a".to_owned()], vec![vec!["a".to_owned()]]);
    check(
        vec![
            "aa".to_owned(),
            "aa".to_owned(),
            "dd".to_owned(),
            "d".to_owned(),
        ],
        vec![
            vec!["aa".to_owned(), "aa".to_owned(), "dd".to_owned()],
            vec!["d".to_owned()],
        ],
    );
    check(
        vec!["ax".to_owned(), "ya".to_owned(), "ax".to_owned()],
        vec![
            vec!["ax".to_owned(), "ax".to_owned()],
            vec!["ya".to_owned()],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0249")]
fn a_shift_preserves_all_offsets_not_just_the_endpoints() {
    let words = ["abc", "axc", "bcd", "byd", "cde", "cze", "axc"];
    check(
        words.map(str::to_owned).to_vec(),
        vec![
            ["abc", "bcd", "cde"].map(str::to_owned).to_vec(),
            ["axc", "axc", "byd", "cze"].map(str::to_owned).to_vec(),
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0249")]
fn all_rotations_form_one_group_even_across_wraparound() {
    for base in ["a", "zz", "az", "abcxyz", "aabbzz", "aaazazz"] {
        let words: Vec<String> = (0..26)
            .map(|delta| {
                base.bytes()
                    .map(|x| char::from(b'a' + (x - b'a' + delta) % 26))
                    .collect()
            })
            .collect();
        check(words.clone(), vec![words]);
    }
}
