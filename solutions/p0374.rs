// 374. Guess Number Higher or Lower
// Idea: Use each comparison to exclude half the remaining interval. Form the midpoint by
// adding half the width to the lower bound.
// Time: O(log n). Space: O(1).

impl Solution {
    #[allow(non_snake_case)]
    unsafe fn guessNumber(n: i32) -> i32 {
        let (mut low, mut high) = (1, n);
        while low < high {
            let mid = low + (high - low) / 2;
            // SAFETY: The judge provides guess, and the interval keeps mid inside 1..=n.
            match unsafe { guess(mid) } {
                0 => return mid,
                -1 => high = mid - 1,
                _ => low = mid + 1,
            }
        }
        low
    }
}
