// 387. First Unique Character in a String
// Idea: Count the letters and scan from the start for the first count of one.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn first_uniq_char(s: String) -> i32 {
        let mut counts = [0; 26];
        for b in s.bytes() {
            counts[(b - b'a') as usize] += 1;
        }
        s.bytes()
            .position(|b| counts[(b - b'a') as usize] == 1)
            .map_or(-1, |i| i as i32)
    }
}
