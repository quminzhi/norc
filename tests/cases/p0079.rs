struct Solution;

#[track_caller]
fn check(rows: Vec<String>, word: String, expected: bool) {
    let board = rows.iter().map(|row| row.chars().collect()).collect();
    assert_eq!(Solution::exist(board, word), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0079")]
fn examples() {
    check(
        vec!["ABCE".to_owned(), "SFCS".to_owned(), "ADEE".to_owned()],
        "ABCCED".to_owned(),
        true,
    );
    check(
        vec!["ABCE".to_owned(), "SFCS".to_owned(), "ADEE".to_owned()],
        "SEE".to_owned(),
        true,
    );
    check(
        vec!["ABCE".to_owned(), "SFCS".to_owned(), "ADEE".to_owned()],
        "ABCB".to_owned(),
        false,
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0079")]
fn case_direction_and_reuse() {
    check(vec!["A".to_owned()], "A".to_owned(), true);
    check(vec!["A".to_owned()], "a".to_owned(), false);
    check(
        vec!["AB".to_owned(), "CD".to_owned()],
        "AD".to_owned(),
        false,
    );
    check(vec!["AB".to_owned()], "ABA".to_owned(), false);
    check(
        vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
        "cba".to_owned(),
        true,
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0079")]
fn explore_alternate_paths() {
    check(
        vec!["ABCE".to_owned(), "SFES".to_owned(), "ADEE".to_owned()],
        "ABCESEEEFS".to_owned(),
        true,
    );
    check(
        vec!["AA".to_owned(), "AA".to_owned()],
        "AAAA".to_owned(),
        true,
    );
    check(
        vec!["AA".to_owned(), "AA".to_owned()],
        "AAAAA".to_owned(),
        false,
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0079")]
fn opposite_directions_along_a_snake() {
    let board = ["ABCD", "HGFE", "IJKL"];
    for (word, expected) in [
        ("ABCDEFGHIJKL", true),
        ("LKJIHGFEDCBA", true),
        ("DIJK", false),
        ("DH", false),
        ("CH", false),
        ("DEFGH", true),
    ] {
        check(board.map(String::from).to_vec(), word.into(), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0079")]
fn matching_counts_cannot_replace_connectivity() {
    let board = ["AaA", "aBa", "AaA"];
    for (word, expected) in [
        ("AaBaA", true),
        ("AaAaAaaA", false),
        ("AA", false),
        ("aBa", true),
        ("BaAaA", true),
    ] {
        check(board.map(String::from).to_vec(), word.into(), expected);
    }
}
