// 364. Nested List Weight Sum II
// Idea: Collect the total value, ordinary depth-weighted sum and maximum depth. Subtract the
// weighted sum from (d + 1) times the total.
// Time: O(n) for n items. Space: O(d) recursion for depth d.

impl Solution {
    pub fn depth_sum_inverse(nested_list: Vec<NestedInteger>) -> i32 {
        fn visit(items: &[NestedInteger], depth: i32) -> (i32, i32, i32) {
            let (mut sum, mut weighted, mut deepest) = (0, 0, 0);
            for entry in items {
                let (s, w, d) = match entry {
                    NestedInteger::Int(v) => (*v, v * depth, depth),
                    NestedInteger::List(inner) => visit(inner, depth + 1),
                };
                sum += s;
                weighted += w;
                deepest = deepest.max(d);
            }
            (sum, weighted, deepest)
        }
        let (total, weighted, d) = visit(&nested_list, 1);
        (d + 1) * total - weighted
    }
}
