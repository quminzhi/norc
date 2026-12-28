// 316. Remove Duplicate Letters
// Idea: Keep a stack of used letters. A larger trailing letter can be replaced by the current
// one only if it will appear again later.
// Time: O(n). Space: O(1) for the fixed alphabet.

impl Solution {
    pub fn remove_duplicate_letters(s: String) -> String {
        let mut remaining = [0; 26];
        let mut used = [false; 26];
        let mut stack = Vec::new();
        let index = |b: u8| (b - b'a') as usize;
        for b in s.bytes() {
            remaining[index(b)] += 1;
        }
        for b in s.bytes() {
            remaining[index(b)] -= 1;
            if used[index(b)] {
                continue;
            }
            while let Some(&last) = stack.last() {
                if last <= b || remaining[index(last)] == 0 {
                    break;
                }
                used[index(last)] = false;
                stack.pop();
            }
            stack.push(b);
            used[index(b)] = true;
        }
        String::from_utf8(stack).unwrap()
    }
}
