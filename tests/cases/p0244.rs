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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0244")]
fn every_pair_agrees_with_a_direct_scan_in_both_orders() {
    let words = ["ax", "a", "aa", "a", "aa", "ab", "aa", "ax", "z", "a", "z"];
    let dict = WordDistance::new(words.map(str::to_owned).to_vec());
    for x in ["ax", "a", "aa", "ab", "z"] {
        for y in ["ax", "a", "aa", "ab", "z"] {
            if x == y {
                continue;
            }
            let mut min = words.len();
            for (i, &first) in words.iter().enumerate() {
                for (j, &second) in words.iter().enumerate() {
                    if first == x && second == y {
                        min = min.min(i.abs_diff(j));
                    }
                }
            }
            assert_eq!(dict.shortest(x.into(), y.into()), min as i32, "{x} {y}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0244")]
fn dictionaries_with_identical_keys_keep_separate_positions() {
    let near = WordDistance::new(["a", "b", "a", "c"].map(str::to_owned).to_vec());
    let far = WordDistance::new(["a", "c", "c", "b"].map(str::to_owned).to_vec());
    for (a, b, d1, d2) in [
        ("a", "b", 1, 3),
        ("b", "c", 2, 1),
        ("a", "c", 1, 1),
        ("b", "a", 1, 3),
    ] {
        assert_eq!(near.shortest(a.into(), b.into()), d1);
        assert_eq!(far.shortest(a.into(), b.into()), d2);
    }
}
