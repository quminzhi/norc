// 150. Evaluate Reverse Polish Notation
// Idea: Stack operands. For an operator, pop its right operand first and push the result.
// Time: O(n) for n tokens. Space: O(n).

impl Solution {
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        let mut stack = Vec::new();
        for token in tokens {
            if let Ok(value) = token.parse::<i32>() {
                stack.push(value);
                continue;
            }
            let right = stack.pop().unwrap();
            let left = stack.pop().unwrap();
            stack.push(match token.as_str() {
                "+" => left + right,
                "-" => left - right,
                "*" => left * right,
                "/" => left / right,
                _ => unreachable!(),
            });
        }
        stack.pop().unwrap()
    }
}
