// 245. Shortest Word Distance III
// Idea: For an equal-word query, compare successive matching indices. For different words
// track the latest occurrence of each.
// Time: O(total input characters). Space: O(1) auxiliary.

impl Solution {
    pub fn shortest_word_distance(words_dict: Vec<String>, word1: String, word2: String) -> i32 {
        if word1 == word2 {
            let mut previous = None;
            let mut best = words_dict.len();
            for (i, w) in words_dict.iter().enumerate() {
                if w == &word1 {
                    if let Some(j) = previous {
                        best = best.min(i - j);
                    }
                    previous = Some(i);
                }
            }
            return best as i32;
        }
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
