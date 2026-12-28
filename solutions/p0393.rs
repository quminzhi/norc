// 393. UTF-8 Validation
// Idea: Track how many continuation bytes remain in the current character. Accept only if the
// final character is complete.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn valid_utf8(data: Vec<i32>) -> bool {
        let mut remaining = 0;
        for b in data {
            if remaining > 0 {
                if b >> 6 != 2 {
                    return false;
                }
                remaining -= 1;
            } else {
                remaining = match b {
                    0..=127 => 0,
                    192..=223 => 1,
                    224..=239 => 2,
                    240..=247 => 3,
                    _ => return false,
                };
            }
        }
        remaining == 0
    }
}
