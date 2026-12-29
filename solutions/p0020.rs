// 20. Valid Parentheses
// Idea: Push the matching closer for every opener and require closers in stack order.
// Time: O(n). Space: O(n).
// Rust focus: Vec::pop returns Option<u8>. Comparing with Some(ch) also handles an empty stack.

impl Solution {
    pub fn is_valid(s: String) -> bool {
        let mut expected = Vec::new();
        for ch in s.bytes() {
            match ch {
                b'(' => expected.push(b')'),
                b'[' => expected.push(b']'),
                b'{' => expected.push(b'}'),
                _ if expected.pop() != Some(ch) => return false,
                _ => {}
            }
        }
        expected.is_empty()
    }
}
