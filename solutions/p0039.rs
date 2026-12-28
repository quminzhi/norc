// 39. Combination Sum
// Idea: Search nondecreasing choices, reusing the current candidate and pruning values above the remainder.
// Time: O(n log n + n^d * d) for depth d = floor(target / min) + 1. Space: O(d + log n) auxiliary.

impl Solution {
    pub fn combination_sum(mut candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        fn build(values: &[i32], left: i32, path: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
            if left == 0 {
                out.push(path.clone());
                return;
            }
            for (i, &v) in values.iter().enumerate() {
                if v > left {
                    break;
                }
                path.push(v);
                build(&values[i..], left - v, path, out);
                path.pop();
            }
        }
        candidates.sort_unstable();
        let mut out = Vec::new();
        build(&candidates, target, &mut Vec::new(), &mut out);
        out
    }
}
