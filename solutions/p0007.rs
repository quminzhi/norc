// 7. Reverse Integer
// Idea: Append signed remainders with checked arithmetic to detect overflow immediately.
// Time: O(d) for d digits. Space: O(1).

impl Solution {
    pub fn reverse(mut x: i32) -> i32 {
        let mut reversed = 0_i32;
        while x != 0 {
            let Some(next) = reversed.checked_mul(10).and_then(|v| v.checked_add(x % 10)) else {
                return 0;
            };
            reversed = next;
            x /= 10;
        }
        reversed
    }
}
