// 70. Climbing Stairs
// Idea: Count paths by the size of the final step and retain only the last two totals.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        let (mut prev, mut ways) = (1, 1);
        for _ in 2..=n {
            (prev, ways) = (ways, prev + ways);
        }
        ways
    }
}
