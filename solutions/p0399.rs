// 399. Evaluate Division
// Idea: Represent each ratio and its reciprocal as weighted edges. For each query, search for
// a path and multiply edge weights.
// Time: O(E + Q(V + E)) expected for Q queries. Space: O(V + E) excluding output.

impl Solution {
    pub fn calc_equation(
        equations: Vec<Vec<String>>,
        values: Vec<f64>,
        queries: Vec<Vec<String>>,
    ) -> Vec<f64> {
        use std::collections::{HashMap, HashSet};
        let mut edges = HashMap::<&str, Vec<(&str, f64)>>::new();
        for (pair, value) in equations.iter().zip(values) {
            let (a, b) = (pair[0].as_str(), pair[1].as_str());
            edges.entry(a).or_default().push((b, value));
            edges.entry(b).or_default().push((a, 1.0 / value));
        }
        queries
            .iter()
            .map(|q| {
                let start = q[0].as_str();
                if !edges.contains_key(start) {
                    return -1.;
                }
                let mut stack = vec![(start, 1.)];
                let mut seen = HashSet::new();
                while let Some((from, ratio)) = stack.pop() {
                    if from == q[1] {
                        return ratio;
                    }
                    if !seen.insert(from) {
                        continue;
                    }
                    for &(to, weight) in &edges[from] {
                        stack.push((to, ratio * weight));
                    }
                }
                -1.
            })
            .collect()
    }
}
