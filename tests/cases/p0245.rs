struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0245")]
fn nearest_pair() {
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "practice".to_owned(),
                "makes".to_owned(),
                "perfect".to_owned(),
                "coding".to_owned(),
                "makes".to_owned()
            ],
            "coding".to_owned(),
            "practice".to_owned()
        ),
        3
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "practice".to_owned(),
                "makes".to_owned(),
                "perfect".to_owned(),
                "coding".to_owned(),
                "makes".to_owned()
            ],
            "makes".to_owned(),
            "coding".to_owned()
        ),
        1
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "practice".to_owned(),
                "makes".to_owned(),
                "perfect".to_owned(),
                "coding".to_owned(),
                "makes".to_owned()
            ],
            "perfect".to_owned(),
            "makes".to_owned()
        ),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0245")]
fn repeated_occurrences() {
    assert_eq!(
        Solution::shortest_word_distance(
            vec!["a".to_owned(), "b".to_owned()],
            "a".to_owned(),
            "b".to_owned()
        ),
        1
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "a".to_owned(),
                "a".to_owned(),
                "c".to_owned(),
                "b".to_owned()
            ],
            "a".to_owned(),
            "b".to_owned()
        ),
        2
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "z".to_owned(),
                "a".to_owned(),
                "b".to_owned(),
                "a".to_owned(),
                "c".to_owned(),
                "z".to_owned()
            ],
            "z".to_owned(),
            "a".to_owned()
        ),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0245")]
fn same_word() {
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "practice".to_owned(),
                "makes".to_owned(),
                "perfect".to_owned(),
                "coding".to_owned(),
                "makes".to_owned()
            ],
            "makes".to_owned(),
            "makes".to_owned()
        ),
        3
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec!["a".to_owned(), "a".to_owned()],
            "a".to_owned(),
            "a".to_owned()
        ),
        1
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "x".to_owned(),
                "a".to_owned(),
                "b".to_owned(),
                "x".to_owned(),
                "z".to_owned(),
                "x".to_owned()
            ],
            "x".to_owned(),
            "x".to_owned()
        ),
        2
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0245")]
fn equal_words_must_use_distinct_positions() {
    for (words, want) in [
        ("x x y y x", 1),
        ("x y x y y y x", 2),
        ("x y y x y y x y x", 2),
        ("x y y y y x", 5),
        ("x y y x x x", 1),
        ("x x x x x x", 1),
    ] {
        let list = words.split_whitespace().map(str::to_owned).collect();
        assert_eq!(
            Solution::shortest_word_distance(list, "x".into(), "x".into()),
            want,
            "{words}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0245")]
fn distinct_queries_choose_the_nearest_pair_not_the_last_pair() {
    for (words, want) in [
        ("x y x z z y", 1),
        ("y z z x z y z z z y", 2),
        ("x z z z y z z x", 3),
    ] {
        for (x, y) in [("x", "y"), ("y", "x")] {
            let list = words.split_whitespace().map(str::to_owned).collect();
            assert_eq!(
                Solution::shortest_word_distance(list, x.into(), y.into()),
                want
            );
        }
    }
}
