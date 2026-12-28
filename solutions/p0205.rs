// 205. Isomorphic Strings
// Idea: Two strings have the same pattern if paired characters always share the same last
// occurrence index.
// Time: O(n). Space: O(1) for ASCII.

impl Solution {
    pub fn is_isomorphic(s: String, t: String) -> bool {
        let mut a = [None; 128];
        let mut b = [None; 128];
        for (i, (x, y)) in s.bytes().zip(t.bytes()).enumerate() {
            let (x, y) = (x as usize, y as usize);
            if a[x] != b[y] {
                return false;
            }
            a[x] = Some(i);
            b[y] = Some(i);
        }
        true
    }
}
