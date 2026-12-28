// 13. Roman to Integer
// Idea: Scan right to left, subtracting a symbol when its right neighbor is larger.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn roman_to_int(s: String) -> i32 {
        let (mut total, mut next) = (0, 0);
        for ch in s.bytes().rev() {
            let value = match ch {
                b'I' => 1,
                b'V' => 5,
                b'X' => 10,
                b'L' => 50,
                b'C' => 100,
                b'D' => 500,
                b'M' => 1000,
                _ => unreachable!(),
            };
            total += if value < next { -value } else { value };
            next = value;
        }
        total
    }
}
