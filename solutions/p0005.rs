// 5. Longest Palindromic Substring
// Idea: Expand every odd and even center, retaining the longest matching byte range.
// Time: O(n^2). Space: O(1) auxiliary.

impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        let bytes = s.as_bytes();
        let mut best = 0..0;
        for center in 0..bytes.len() {
            for mut right in [center, center + 1] {
                let mut left = center;
                while left > 0 && right < bytes.len() && bytes[left - 1] == bytes[right] {
                    left -= 1;
                    right += 1;
                }
                if right - left > best.len() {
                    best = left..right;
                }
            }
        }
        s[best].to_owned()
    }
}
