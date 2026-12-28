// 43. Multiply Strings
// Idea: Accumulate digit products by decimal position, then carry from right to left.
// Time: O(m * n). Space: O(m + n).

impl Solution {
    pub fn multiply(num1: String, num2: String) -> String {
        if num1 == "0" || num2 == "0" {
            return "0".into();
        }
        let mut digits = vec![0_u32; num1.len() + num2.len()];
        for (i, a) in num1.bytes().enumerate() {
            for (j, b) in num2.bytes().enumerate() {
                digits[i + j + 1] += u32::from(a - b'0') * u32::from(b - b'0');
            }
        }
        for i in (1..digits.len()).rev() {
            digits[i - 1] += digits[i] / 10;
            digits[i] %= 10;
        }
        digits
            .into_iter()
            .skip_while(|&d| d == 0)
            .map(|d| (b'0' + d as u8) as char)
            .collect()
    }
}
