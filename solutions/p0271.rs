// 271. Encode and Decode Strings
// Idea: Prefix each string with its decimal byte length and a marker. Decode by consuming
// exactly that many bytes after each marker.
// Time: O(b + n) for b input bytes and n strings on fixed-width machines. Space: O(1)
// auxiliary excluding output.

struct Codec;
impl Codec {
    fn encode(strs: Vec<String>) -> String {
        use std::fmt::Write;
        let mut encoded = String::new();
        for word in strs {
            write!(encoded, "{}#{word}", word.len()).unwrap();
        }
        encoded
    }
    fn decode(encoded: String) -> Vec<String> {
        let mut input = encoded.as_str();
        let mut words = vec![];
        while !input.is_empty() {
            let (n, tail) = input.split_once('#').unwrap();
            let (word, rest) = tail.split_at(n.parse().unwrap());
            words.push(word.to_owned());
            input = rest;
        }
        words
    }
}
