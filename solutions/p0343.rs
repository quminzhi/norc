// 343. Integer Break
// Idea: Replacing a part above four by 3 and the remainder improves the product. Keep the
// final 2, 3 or 4 intact.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn integer_break(n: i32) -> i32 {
        if n < 4 {
            return n - 1;
        }
        let (mut left, mut product) = (n, 1);
        while left > 4 {
            left -= 3;
            product *= 3;
        }
        product * left
    }
}
