// 159. Longest Substring with At Most Two Distinct Characters
// Idea: Expand a window and remove leading bytes until at most two letter counts are nonzero.
// Time: O(n). Space: O(1) for the ASCII alphabet.

impl Solution {
    pub fn length_of_longest_substring_two_distinct(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut counts = [0; 128];
        let (mut left, mut distinct, mut best) = (0, 0, 0);
        for (right, &ch) in bytes.iter().enumerate() {
            let count = &mut counts[ch as usize];
            if *count == 0 {
                distinct += 1;
            }
            *count += 1;
            while distinct > 2 {
                let count = &mut counts[bytes[left] as usize];
                *count -= 1;
                if *count == 0 {
                    distinct -= 1;
                }
                left += 1;
            }
            best = best.max(right + 1 - left);
        }
        best as i32
    }
}
