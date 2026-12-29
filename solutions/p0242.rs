// 242. Valid Anagram
// Idea: Add a count for each letter in s and subtract for t. Every balance must end at zero.
// Time: O(|s| + |t|). Space: O(1) for the alphabet.
// Rust focus: A byte literal such as b'a' has type u8. Array indices require usize.

impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        let mut balance = [0; 26];
        for b in s.bytes() {
            balance[(b - b'a') as usize] += 1;
        }
        for b in t.bytes() {
            balance[(b - b'a') as usize] -= 1;
        }
        balance.into_iter().all(|count| count == 0)
    }
}
