// 9. Palindrome Number
// Idea: Reverse just the lower half of the digits and skip the middle digit for odd lengths.
// Time: O(d) for d digits. Space: O(1).
// Rust focus: A mut parameter lets the function reassign its local copy of an i32.

impl Solution {
    pub fn is_palindrome(mut x: i32) -> bool {
        if x < 0 || (x != 0 && x % 10 == 0) {
            return false;
        }
        let mut reversed = 0;
        while x > reversed {
            reversed = reversed * 10 + x % 10;
            x /= 10;
        }
        x == reversed || x == reversed / 10
    }
}
