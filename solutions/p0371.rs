// 371. Sum of Two Integers
// Idea: XOR combines bits without carry. Shift the overlapping one bits left and repeat until
// no carry remains.
// Time: O(w) for w bits. Space: O(1).

impl Solution {
    pub fn get_sum(a: i32, b: i32) -> i32 {
        let (mut value, mut carry) = (a, b);
        while carry != 0 {
            (value, carry) = (value ^ carry, (value & carry) << 1);
        }
        value
    }
}
