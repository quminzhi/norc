// 131. Palindrome Partitioning
// Idea: Precompute palindromic intervals, then try each valid next cut by backtracking.
// Time: O(n * 2^n) worst case. Space: O(n^2) excluding output.

impl Solution {
    pub fn partition(s: String) -> Vec<Vec<String>> {
        fn search(
            s: &str,
            start: usize,
            pal: &[Vec<bool>],
            path: &mut Vec<String>,
            out: &mut Vec<Vec<String>>,
        ) {
            if start == s.len() {
                out.push(path.clone());
                return;
            }
            for end in start..s.len() {
                if pal[start][end] {
                    path.push(s[start..=end].to_owned());
                    search(s, end + 1, pal, path, out);
                    path.pop();
                }
            }
        }
        let n = s.len();
        let mut pal = vec![vec![false; n]; n];
        let bytes = s.as_bytes();
        for i in (0..n).rev() {
            for j in i..n {
                pal[i][j] = bytes[i] == bytes[j] && (j - i < 2 || pal[i + 1][j - 1]);
            }
        }
        let mut result = Vec::new();
        search(&s, 0, &pal, &mut Vec::new(), &mut result);
        result
    }
}
