// 392. Is Subsequence
// Idea: Take the earliest match for each requested character, leaving the largest possible
// suffix for later matches.
// Time: O(|s| + |t|). Space: O(1).

impl Solution {
    pub fn is_subsequence(s: String, t: String) -> bool {
        let mut text = t.bytes();
        s.bytes().all(|wanted| text.any(|b| b == wanted))
    }
}
