#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0244")]
fn several_queries() {
    let dict = WordDistance::new(
        ["practice", "makes", "perfect", "coding", "makes"]
            .map(str::to_owned)
            .to_vec(),
    );
    assert_eq!(dict.shortest("coding".into(), "practice".into()), 3);
    assert_eq!(dict.shortest("makes".into(), "coding".into()), 1);
    assert_eq!(dict.shortest("practice".into(), "coding".into()), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0244")]
fn last_occurrence_can_win() {
    let dict = WordDistance::new(
        ["a", "a", "a", "z", "b", "z", "c", "a"]
            .map(str::to_owned)
            .to_vec(),
    );
    assert_eq!(dict.shortest("a".into(), "b".into()), 2);
    assert_eq!(dict.shortest("c".into(), "a".into()), 1);
    assert_eq!(dict.shortest("b".into(), "c".into()), 2);
    assert_eq!(dict.shortest("z".into(), "b".into()), 1);
}
