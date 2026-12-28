// 249. Group Shifted Strings
// Idea: Normalize each word to its modular offsets from the first letter. Equal vectors
// identify the same shift class.
// Time: O(total characters) expected. Space: O(total characters).

impl Solution {
    pub fn group_strings(strings: Vec<String>) -> Vec<Vec<String>> {
        let mut classes = std::collections::HashMap::<Vec<u8>, Vec<String>>::new();
        for word in strings {
            let first = word.as_bytes()[0];
            let offsets = word.bytes().map(|b| (b + 26 - first) % 26).collect();
            classes.entry(offsets).or_default().push(word);
        }
        classes.into_values().collect()
    }
}
