// 319. Bulb Switcher
// Idea: Bulb i is toggled once per divisor. Divisors pair up except at perfect squares, so
// exactly floor(sqrt(n)) bulbs stay on.
// Time: O(1) for a fixed-width integer. Space: O(1).

impl Solution {
    pub fn bulb_switch(n: i32) -> i32 {
        n.isqrt()
    }
}
