// 8. String to Integer (atoi)
// Idea: Accumulate signed digits directly so saturating arithmetic also handles i32::MIN.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn my_atoi(s: String) -> i32 {
        let mut bytes = s.trim_start_matches(' ').bytes().peekable();
        let sign = match bytes.peek() {
            Some(b'-') => {
                bytes.next();
                -1
            }
            Some(b'+') => {
                bytes.next();
                1
            }
            _ => 1,
        };
        let mut value = 0_i32;
        for ch in bytes.take_while(u8::is_ascii_digit) {
            value = value
                .saturating_mul(10)
                .saturating_add(sign * i32::from(ch - b'0'));
        }
        value
    }
}
