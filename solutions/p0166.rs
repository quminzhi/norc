// 166. Fraction to Recurring Decimal
// Idea: Simulate long division. A repeated remainder marks the start of the repeating digits.
// Time: O(d) expected for d output characters. Space: O(d).

use std::collections::HashMap;

impl Solution {
    pub fn fraction_to_decimal(numerator: i32, denominator: i32) -> String {
        let mut text = String::new();
        if numerator != 0 && (numerator < 0) != (denominator < 0) {
            text.push('-');
        }
        let a = i64::from(numerator).abs();
        let b = i64::from(denominator).abs();
        text.push_str(&(a / b).to_string());
        let mut remainder = a % b;
        if remainder == 0 {
            return text;
        }
        text.push('.');
        let mut positions = HashMap::new();
        while remainder != 0 {
            if let Some(first) = positions.insert(remainder, text.len()) {
                text.insert(first, '(');
                text.push(')');
                break;
            }
            remainder *= 10;
            text.push((b'0' + (remainder / b) as u8) as char);
            remainder %= b;
        }
        text
    }
}
