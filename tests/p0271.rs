// 271. Encode and Decode Strings (Medium)
// https://leetcode.com/problems/encode-and-decode-strings/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Implement a stateless Codec. Encode a vector of arbitrary strings into a single string and
// decode that string to recover the original vector exactly. Distinguish an empty vector from
// one empty string. Decode only valid encodings. The format is up to you.

#[cfg(not(feature = "reference"))]
struct Codec;
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Codec {
    fn encode(strs: Vec<String>) -> String {
        todo!()
    }
    fn decode(encoded: String) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0271.rs");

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
