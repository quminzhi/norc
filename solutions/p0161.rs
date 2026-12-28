// 161. One Edit Distance
// Idea: At the first mismatch, skip a character in the longer string or in both if lengths match.
// Time: O(m + n). Space: O(1).

impl Solution {
    pub fn is_one_edit_distance(s: String, t: String) -> bool {
        let (mut a, mut b) = (s.as_bytes(), t.as_bytes());
        if a.len() > b.len() {
            std::mem::swap(&mut a, &mut b);
        }
        if b.len() - a.len() > 1 {
            return false;
        }
        for i in 0..a.len() {
            if a[i] != b[i] {
                let skip = usize::from(a.len() == b.len());
                return a[i + skip..] == b[i + 1..];
            }
        }
        a.len() != b.len()
    }
}
