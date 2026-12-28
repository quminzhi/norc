// 62. Unique Paths
// Idea: Each path chooses the positions of its down steps. Compute the binomial coefficient incrementally.
// Time: O(min(m, n)). Space: O(1).

impl Solution {
    pub fn unique_paths(m: i32, n: i32) -> i32 {
        let total = m + n - 2;
        let choose = m.min(n) - 1;
        let mut ways = 1_i64;
        for i in 1..=choose {
            ways = ways * i64::from(total - choose + i) / i64::from(i);
        }
        ways as i32
    }
}
