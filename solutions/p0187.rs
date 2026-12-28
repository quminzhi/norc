// 187. Repeated DNA Sequences
// Idea: Track which ten-byte windows have appeared and emit each on its second occurrence.
// Time: O(n) expected. Space: O(min(n, 4^10)).

use std::collections::HashMap;

impl Solution {
    pub fn find_repeated_dna_sequences(s: String) -> Vec<String> {
        let mut counts = HashMap::new();
        let mut result = Vec::new();
        for window in s.as_bytes().windows(10) {
            let count = counts.entry(window).or_insert(0);
            *count += 1;
            if *count == 2 {
                result.push(std::str::from_utf8(window).unwrap().to_owned());
            }
        }
        result
    }
}
