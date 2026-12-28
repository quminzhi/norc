// 389. Find the Difference
// Idea: XOR all bytes from both strings. Equal bytes cancel in pairs, leaving the extra
// letter.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn find_the_difference(s: String, t: String) -> char {
        s.bytes().chain(t.bytes()).fold(0, |acc, b| acc ^ b) as char
    }
}
