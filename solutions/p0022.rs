// 22. Generate Parentheses
// Idea: Track unused opening brackets and unmatched opens, extending only valid prefixes.
// Time: O(n * C_n) for Catalan number C_n. Space: O(n) auxiliary.

impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        fn extend(left: i32, open: i32, prefix: &mut String, result: &mut Vec<String>) {
            if left == 0 && open == 0 {
                result.push(prefix.clone());
                return;
            }
            if left > 0 {
                prefix.push('(');
                extend(left - 1, open + 1, prefix, result);
                prefix.pop();
            }
            if open > 0 {
                prefix.push(')');
                extend(left, open - 1, prefix, result);
                prefix.pop();
            }
        }
        let mut result = Vec::new();
        extend(n, 0, &mut String::new(), &mut result);
        result
    }
}
