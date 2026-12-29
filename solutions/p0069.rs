// 69. Sqrt(x)
// Idea: Binary search the largest feasible square root, using division to avoid overflowing a square.
// Time: O(log(x + 1)). Space: O(1).
// Rust focus: Tuple patterns can mark each binding mut independently. Here both bounds change.

impl Solution {
    pub fn my_sqrt(x: i32) -> i32 {
        if x < 2 {
            return x;
        }
        let (mut lo, mut hi) = (1, x / 2 + 1);
        while lo < hi {
            let mid = lo + (hi - lo + 1) / 2;
            if mid <= x / mid {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        lo
    }
}
