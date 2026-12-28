// 385. Mini Parser
// Idea: Keep one list per open bracket. Append parsed numbers immediately and attach each
// completed list to its parent.
// Time: O(n). Space: O(depth) stack frames plus the result.

impl Solution {
    pub fn deserialize(s: String) -> NestedInteger {
        use NestedInteger::{Int, List};
        let mut stack = vec![Vec::<NestedInteger>::new()];
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'[' => stack.push(Vec::new()),
                b']' => {
                    let items = stack.pop().unwrap();
                    stack.last_mut().unwrap().push(List(items));
                }
                b',' => {}
                _ => {
                    let start = i;
                    while i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() {
                        i += 1;
                    }
                    let n = s[start..=i].parse().unwrap();
                    stack.last_mut().unwrap().push(Int(n));
                }
            }
            i += 1;
        }
        stack[0].pop().unwrap()
    }
}
