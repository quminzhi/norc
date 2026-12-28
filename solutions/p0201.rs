// 201. Bitwise AND of Numbers Range
// Idea: Clear the lowest set bit of right until it reaches the common high-bit prefix of both
// bounds.
// Time: O(32) at most. Space: O(1).

impl Solution {
    pub fn range_bitwise_and(left: i32, right: i32) -> i32 {
        let mut common = right;
        while common > left {
            common &= common - 1;
        }
        common
    }
}
