// 14. Longest Common Prefix
// Idea: Shrink the shared prefix of the first word as each new word is compared.
// Time: O(n + L) for n words with L letters in total. Space: O(1) auxiliary.
// Rust focus: The prefix borrows the first String. Only to_owned allocates the returned String.

impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let mut prefix = strs[0].as_str();
        for word in &strs[1..] {
            let shared = prefix
                .bytes()
                .zip(word.bytes())
                .take_while(|(a, b)| a == b)
                .count();
            prefix = &prefix[..shared];
            if prefix.is_empty() {
                break;
            }
        }
        prefix.to_owned()
    }
}
