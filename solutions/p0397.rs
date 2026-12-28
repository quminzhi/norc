// 397. Integer Replacement
// Idea: Prefer the odd-number adjustment that gives a multiple of four, except that 3 reaches
// 1 faster through 2. Widen before incrementing.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn integer_replacement(n: i32) -> i32 {
        let mut x = i64::from(n);
        let mut steps = 0;
        while x > 1 {
            if x % 2 == 0 {
                x /= 2;
            } else if x == 3 || x % 4 == 1 {
                x -= 1;
            } else {
                x += 1;
            }
            steps += 1;
        }
        steps
    }
}
