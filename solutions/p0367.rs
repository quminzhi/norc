// 367. Valid Perfect Square
// Idea: Binary search for a root, widening the candidate before multiplication so the square
// cannot overflow.
// Time: O(log num). Space: O(1).

impl Solution {
    pub fn is_perfect_square(num: i32) -> bool {
        let target = i64::from(num);
        let (mut lo, mut hi) = (1, target);
        while lo <= hi {
            let mid = lo + (hi - lo) / 2;
            match (mid * mid).cmp(&target) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid - 1,
                std::cmp::Ordering::Equal => return true,
            }
        }
        false
    }
}
