// 394. Decode String
// Idea: Record the output offset and count at each opening bracket. On closing, append the
// completed suffix the remaining number of times.
// Time: O(input length + output length) amortized. Space: O(depth) auxiliary.

impl Solution {
    pub fn decode_string(s: String) -> String {
        let mut out = String::new();
        let mut stack = Vec::new();
        let mut k = 0;
        for b in s.bytes() {
            match b {
                b'0'..=b'9' => k = 10 * k + (b - b'0') as usize,
                b'[' => {
                    stack.push((out.len(), k));
                    k = 0;
                }
                b']' => {
                    let (start, copies) = stack.pop().unwrap();
                    let end = out.len();
                    for _ in 1..copies {
                        out.extend_from_within(start..end);
                    }
                }
                _ => out.push(b as char),
            }
        }
        out
    }
}
