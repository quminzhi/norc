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
