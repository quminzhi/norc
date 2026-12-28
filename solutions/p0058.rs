// 58. Length of Last Word
// Idea: Scan from the end for the last nonempty run of letters and count its ASCII bytes.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn length_of_last_word(s: String) -> i32 {
        s.split_ascii_whitespace().next_back().unwrap().len() as i32
    }
}
