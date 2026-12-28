// 202. Happy Number
// Idea: Advance two copies by one and two digit-square steps. They meet at 1 or inside a
// different cycle.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn is_happy(n: i32) -> bool {
        fn step(mut x: i32) -> i32 {
            let mut sum = 0;
            while x > 0 {
                let digit = x % 10;
                sum += digit * digit;
                x /= 10;
            }
            sum
        }
        let (mut slow, mut fast) = (n, n);
        loop {
            slow = step(slow);
            fast = step(step(fast));
            if slow == fast {
                return slow == 1;
            }
        }
    }
}
