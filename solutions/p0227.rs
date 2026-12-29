// 227. Basic Calculator II
// Idea: Keep a completed sum and the current signed term. Fold multiplication and division
// into the term before adding it to the sum.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn calculate(s: String) -> i32 {
        let (mut total, mut term, mut number) = (0i64, 0i64, 0i64);
        let mut op = b'+';
        for c in s.bytes().chain(std::iter::once(b'+')) {
            if c == b' ' {
                continue;
            }
            if c.is_ascii_digit() {
                number = 10 * number + i64::from(c - b'0');
                continue;
            }
            match op {
                b'+' => {
                    total += term;
                    term = number;
                }
                b'-' => {
                    total += term;
                    term = -number;
                }
                b'*' => term *= number,
                b'/' => term /= number,
                _ => unreachable!(),
            }
            op = c;
            number = 0;
        }
        (total + term) as i32
    }
}
