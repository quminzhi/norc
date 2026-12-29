struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0243")]
fn nearest_pair() {
    assert_eq!(
        Solution::shortest_distance(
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
        Solution::shortest_distance(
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
        Solution::shortest_distance(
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
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0243")]
fn repeated_occurrences() {
    assert_eq!(
        Solution::shortest_distance(
            vec!["a".to_owned(), "b".to_owned()],
            "a".to_owned(),
            "b".to_owned()
        ),
        1
    );
    assert_eq!(
        Solution::shortest_distance(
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
        Solution::shortest_distance(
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
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0243")]
fn late_occurrences_improve_the_answer_in_either_direction() {
    let words = [
        "sun", "moon", "sun", "moon", "sky", "sun", "sea", "air", "air", "moon",
    ];
    for (a, b, want) in [
        ("sun", "moon", 1),
        ("sun", "air", 2),
        ("sky", "air", 3),
        ("sea", "moon", 3),
        ("sky", "sea", 2),
    ] {
        for (x, y) in [(a, b), (b, a)] {
            assert_eq!(
                Solution::shortest_distance(words.map(str::to_owned).to_vec(), x.into(), y.into()),
                want,
                "{x} {y}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0243")]
fn only_one_pair_and_all_intervening_words_are_similar() {
    for gap in [1, 2, 6, 30, 99] {
        let mut words = vec!["aa".to_string(); gap + 1];
        words[0] = "a".into();
        words[gap] = "aaa".into();
        assert_eq!(
            Solution::shortest_distance(words, "aaa".into(), "a".into()),
            gap as i32
        );
    }
}
