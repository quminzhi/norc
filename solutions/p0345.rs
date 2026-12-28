// 345. Reverse Vowels of a String
// Idea: Move inward from both ends of a byte buffer until both ends are vowels, then swap.
// Time: O(n). Space: O(1) beyond the input buffer.

impl Solution {
    pub fn reverse_vowels(s: String) -> String {
        let vowel = |b: u8| matches!(b.to_ascii_lowercase(), b'a' | b'e' | b'i' | b'o' | b'u');
        let mut bytes = s.into_bytes();
        let (mut left, mut right) = (0, bytes.len());
        while left < right {
            if !vowel(bytes[left]) {
                left += 1;
            } else if !vowel(bytes[right - 1]) {
                right -= 1;
            } else {
                right -= 1;
                bytes.swap(left, right);
                left += 1;
            }
        }
        String::from_utf8(bytes).unwrap()
    }
}
