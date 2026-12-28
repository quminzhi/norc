// 40. Combination Sum II
// Idea: Sort, use each position at most once and skip equal siblings at the same search depth.
// Time: O(n * 2^n) worst case. Space: O(n) auxiliary.

impl Solution {
    pub fn combination_sum2(mut candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        fn build(values: &[i32], left: i32, path: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
            if left == 0 {
                out.push(path.clone());
                return;
            }
            for (i, &v) in values.iter().enumerate() {
                if v > left {
                    break;
                }
                if i > 0 && v == values[i - 1] {
                    continue;
                }
                path.push(v);
                build(&values[i + 1..], left - v, path, out);
                path.pop();
            }
        }
        candidates.sort_unstable();
        let mut out = Vec::new();
        build(&candidates, target, &mut Vec::new(), &mut out);
        out
    }
}
