// 365. Water and Jug Problem
// Idea: Check total capacity first. The attainable totals within capacity are precisely the
// multiples of the capacities' greatest common divisor.
// Time: O(log(min(x,y))). Space: O(1).

impl Solution {
    pub fn can_measure_water(x: i32, y: i32, target: i32) -> bool {
        if target > x + y {
            return false;
        }
        let (mut a, mut b) = (x, y);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        target % a == 0
    }
}
