// 77. Combinations
// Idea: Build increasing sequences, stopping each loop where too few numbers remain to fill the suffix.
// Time: O(k * C(n, k)). Space: O(k) auxiliary.

impl Solution {
    pub fn combine(n: i32, k: i32) -> Vec<Vec<i32>> {
        fn extend(start: i32, n: i32, left: i32, path: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
            if left == 0 {
                out.push(path.clone());
                return;
            }
            for next in start..=n - left + 1 {
                path.push(next);
                extend(next + 1, n, left - 1, path, out);
                path.pop();
            }
        }
        let mut out = Vec::new();
        extend(1, n, k, &mut Vec::new(), &mut out);
        out
    }
}
