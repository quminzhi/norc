// 356. Line Reflection
// Idea: The two extreme x coordinates determine twice the axis coordinate. Look up every
// reflected point in a set.
// Time: O(n) expected. Space: O(n).

impl Solution {
    pub fn is_reflected(points: Vec<Vec<i32>>) -> bool {
        let set: std::collections::HashSet<_> = points
            .into_iter()
            .map(|p| (i64::from(p[0]), p[1]))
            .collect();
        let min = set.iter().map(|p| p.0).min().unwrap();
        let max = set.iter().map(|p| p.0).max().unwrap();
        set.iter().all(|&(x, y)| set.contains(&(min + max - x, y)))
    }
}
