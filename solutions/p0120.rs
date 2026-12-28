// 120. Triangle
// Idea: Work upward, replacing each lower cost by the current value plus its cheaper child.
// Time: O(n) for n entries. Space: O(r) for r rows.

impl Solution {
    pub fn minimum_total(triangle: Vec<Vec<i32>>) -> i32 {
        let mut rows = triangle.into_iter().rev();
        let mut costs = rows.next().unwrap();
        for row in rows {
            for (i, value) in row.into_iter().enumerate() {
                costs[i] = value + costs[i].min(costs[i + 1]);
            }
        }
        costs[0]
    }
}
