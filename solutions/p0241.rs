// 241. Different Ways to Add Parentheses
// Idea: Choose each operator as the final operation. Combine every left result with every
// right result, keeping repeated values.
// Time: O(4^m) upper bound for m operators. Space: O(4^m) upper bound including results.

impl Solution {
    pub fn diff_ways_to_compute(expression: String) -> Vec<i32> {
        fn evaluate(s: &str) -> Vec<i32> {
            let mut results = Vec::new();
            for (i, c) in s.bytes().enumerate() {
                if c.is_ascii_digit() {
                    continue;
                }
                let left = evaluate(&s[..i]);
                let right = evaluate(&s[i + 1..]);
                for a in left {
                    for &b in &right {
                        results.push(match c {
                            b'+' => a + b,
                            b'-' => a - b,
                            b'*' => a * b,
                            _ => unreachable!(),
                        });
                    }
                }
            }
            if results.is_empty() {
                results.push(s.parse().unwrap());
            }
            results
        }
        evaluate(&expression)
    }
}
