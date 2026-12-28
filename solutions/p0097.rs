// 97. Interleaving String
// Idea: Track reachable pairs of source prefixes. Each target character consumes one byte from either source.
// Time: O((m + 1) * (n + 1)). Space: O(min(m, n) + 1).

impl Solution {
    pub fn is_interleave(s1: String, s2: String, s3: String) -> bool {
        if s1.len() + s2.len() != s3.len() {
            return false;
        }
        let (mut a, mut b, target) = (s1.as_bytes(), s2.as_bytes(), s3.as_bytes());
        if a.len() < b.len() {
            std::mem::swap(&mut a, &mut b);
        }
        let mut reachable = vec![false; b.len() + 1];
        reachable[0] = true;
        for j in 0..b.len() {
            reachable[j + 1] = reachable[j] && b[j] == target[j];
        }
        for (i, &ca) in a.iter().enumerate() {
            reachable[0] &= ca == target[i];
            for (j, &cb) in b.iter().enumerate() {
                let wanted = target[i + j + 1];
                reachable[j + 1] =
                    (reachable[j + 1] && ca == wanted) || (reachable[j] && cb == wanted);
            }
        }
        reachable[b.len()]
    }
}
