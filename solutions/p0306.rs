// 306. Additive Number
// Idea: Try every legal pair of initial cuts. All subsequent parts are then forced. Use u128
// since no input has more than 35 digits.
// Time: O(n^3). Space: O(n) for decimal formatting.

impl Solution {
    pub fn is_additive_number(num: String) -> bool {
        let n = num.len();
        for i in 1..n {
            if i > 1 && num.starts_with('0') {
                break;
            }
            let first = num[..i].parse::<u128>().unwrap();
            for j in i + 1..n {
                if j > i + 1 && num.as_bytes()[i] == b'0' {
                    break;
                }
                let (mut a, mut b) = (first, num[i..j].parse::<u128>().unwrap());
                let mut rest = &num[j..];
                while !rest.is_empty() {
                    let sum = a + b;
                    let digits = sum.to_string();
                    let Some(tail) = rest.strip_prefix(&digits) else {
                        break;
                    };
                    (a, b) = (b, sum);
                    rest = tail;
                }
                if rest.is_empty() {
                    return true;
                }
            }
        }
        false
    }
}
