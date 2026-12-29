// 66. Plus One
// Idea: Propagate the carry from right to left until a digit smaller than nine absorbs it.
// Time: O(n). Space: O(1) auxiliary.
// Rust focus: The borrow from iter_mut ends before insert can reallocate the buffer.

impl Solution {
    pub fn plus_one(mut digits: Vec<i32>) -> Vec<i32> {
        for d in digits.iter_mut().rev() {
            if *d < 9 {
                *d += 1;
                return digits;
            }
            *d = 0;
        }
        digits.insert(0, 1);
        digits
    }
}
