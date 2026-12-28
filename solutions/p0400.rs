// 400. Nth Digit
// Idea: Skip whole groups of equal-width integers. Divide the remaining zero-based offset
// into a number offset and a digit offset.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn find_nth_digit(n: i32) -> i32 {
        let (mut width, mut first, mut offset) = (1_i64, 1_i64, i64::from(n) - 1);
        while offset >= 9 * first * width {
            offset -= 9 * first * width;
            first *= 10;
            width += 1;
        }
        let value = first + offset / width;
        let places = width - 1 - offset % width;
        (value / 10_i64.pow(places as u32) % 10) as i32
    }
}
