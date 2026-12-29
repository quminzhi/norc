fn round_trip(words: &[&str]) {
    let input = words.iter().map(|w| w.to_string()).collect();
    assert_eq!(Codec::decode(Codec::encode(input)), words);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0271")]
fn empty_and_repeated() {
    round_trip(&[]);
    round_trip(&[""]);
    round_trip(&["", "x", "x", ""]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0271")]
fn embedded_delimiters() {
    round_trip(&["hello", "world"]);
    round_trip(&["#", "3#abc", "12", "\0", "a\nb"]);
    round_trip(&["ñ", "Ω", "😀"]);
    assert_ne!(
        Codec::encode(vec!["ab".into(), "c".into()]),
        Codec::encode(vec!["a".into(), "bc".into()])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0271")]
fn empty_elements_and_lengths_at_decimal_boundaries() {
    for size in [1, 9, 10, 11, 99, 100, 101] {
        let word = "a".repeat(size);
        round_trip(&["", &word, "", &word, ""]);
    }
    round_trip(&["", "", "", ""]);
    round_trip(&["🦀#", "a\0b", "12:hello", "e\u{301}", "你好", "\r\n"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0271")]
fn ambiguous_joins_stay_distinct_even_if_decoded_out_of_order() {
    let inputs = [
        vec!["ab", "c"],
        vec!["abc"],
        vec!["a", "bc"],
        vec!["", "abc"],
        vec!["abc", ""],
        vec!["a", "", "bc"],
    ];
    let mut codes = std::collections::HashSet::new();
    let mut saved = Vec::new();
    for words in inputs {
        let code = Codec::encode(words.iter().map(|s| s.to_string()).collect());
        assert!(codes.insert(code.clone()));
        saved.push((code, words));
    }
    for (code, words) in saved.into_iter().rev() {
        assert_eq!(Codec::decode(code), words);
    }
}
