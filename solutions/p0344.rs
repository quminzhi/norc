// 344. Reverse String
// Idea: Swap mirrored positions until the two ends meet.
// Time: O(n). Space: O(1).
// Rust focus: Vec<char> indexes Unicode scalar values. String offsets count UTF-8 bytes.

#[allow(clippy::ptr_arg)]
impl Solution {
    pub fn reverse_string(s: &mut Vec<char>) {
        let n = s.len();
        for i in 0..n / 2 {
            s.swap(i, n - 1 - i);
        }
    }
}
