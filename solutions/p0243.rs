// 243. Shortest Word Distance
// Idea: Keep the latest index of each word. Any closer pair must involve a newly seen
// occurrence.
// Time: O(total input characters). Space: O(1) auxiliary.

impl Solution {
    pub fn shortest_distance(words_dict: Vec<String>, word1: String, word2: String) -> i32 {
        let (mut a, mut b) = (None, None);
        let mut best = words_dict.len();
        for (i, word) in words_dict.iter().enumerate() {
            if word == &word1 {
                a = Some(i);
            }
            if word == &word2 {
                b = Some(i);
            }
            if let (Some(x), Some(y)) = (a, b) {
                best = best.min(x.abs_diff(y));
            }
        }
        best as i32
    }
}
