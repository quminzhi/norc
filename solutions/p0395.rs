// 395. Longest Substring with At Least K Repeating Characters
// Idea: A letter occurring fewer than k times cannot belong to any answer in this slice.
// Split at all its occurrences and search each remaining part independently.
// Time: O(26n) because each split removes a letter. Space: O(26) stack frames with fixed-size
// counts.

impl Solution {
    pub fn longest_substring(s: String, k: i32) -> i32 {
        fn best(s: &[u8], k: usize) -> usize {
            if s.len() < k {
                return 0;
            }
            let mut counts = [0; 26];
            for &b in s {
                counts[(b - b'a') as usize] += 1;
            }
            let Some(index) = counts.iter().position(|&n| n > 0 && n < k) else {
                return s.len();
            };
            s.split(|&b| (b - b'a') as usize == index)
                .map(|p| best(p, k))
                .max()
                .unwrap_or(0)
        }
        best(s.as_bytes(), k as usize) as i32
    }
}
