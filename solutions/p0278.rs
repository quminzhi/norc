// 278. First Bad Version
// Idea: Keep the first bad release in a closed interval and halve it using the monotone
// oracle. Compute the midpoint from the interval width.
// Time: O(log n) oracle calls. Space: O(1).

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let (mut lo, mut hi) = (1, n);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.isBadVersion(mid) {
                hi = mid
            } else {
                lo = mid + 1
            }
        }
        lo
    }
}
