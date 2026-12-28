// 49. Group Anagrams
// Idea: Use the histogram of lowercase letters as a key and move matching words into the same group.
// Time: O(n + L) expected for n words with L letters. Space: O(n) excluding string contents.

impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups = std::collections::HashMap::new();
        for word in strs {
            let mut counts = [0_u32; 26];
            for ch in word.bytes() {
                counts[(ch - b'a') as usize] += 1;
            }
            groups.entry(counts).or_insert_with(Vec::new).push(word);
        }
        groups.into_values().collect()
    }
}
