// 318. Maximum Product of Word Lengths
// Idea: Encode the letters of each word in a 26-bit mask. Two words are compatible exactly
// when their bitwise intersection is zero.
// Time: O(L + n^2) for n words with L letters total. Space: O(n).

impl Solution {
    pub fn max_product(words: Vec<String>) -> i32 {
        let masks: Vec<_> = words
            .iter()
            .map(|word| word.bytes().fold(0u32, |mask, b| mask | (1 << (b - b'a'))))
            .collect();
        let mut best = 0;
        for i in 0..words.len() {
            for j in 0..i {
                if masks[i] & masks[j] == 0 {
                    best = best.max(words[i].len() * words[j].len());
                }
            }
        }
        best as i32
    }
}
