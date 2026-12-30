// 69. Sqrt(x) (Easy)
// https://leetcode.com/problems/sqrtx/
//
// For a nonnegative signed 32-bit integer x, return the unique nonnegative integer r such
// that r squared <= x < (r + 1) squared. Do not call a built-in square-root or exponentiation
// function. Be careful near the upper input limit.

impl Solution {
    pub fn my_sqrt(x: i32) -> i32 {
        let mut low = 0;
        let mut high = x.min(46_340);
        while low < high {
            let mid = (low + high + 1) / 2;
            // return the first match or the last one less than target
            if mid * mid <= x {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        low
    }

    // pub fn my_sqrt(x: i32) -> i32 {
    //     let mut low = 0;
    //     let mut high = x.min(46_340);
    //     while low < high {
    //         let mid = (low + high) / 2;
    //         // return the last match or the first one greater than target
    //         if mid * mid >= x {
    //             high = mid;
    //         } else {
    //             low = mid + 1;
    //         }
    //     }
    //     if low * low > x {
    //         return low - 1
    //     }
    //     low
    // }
}

// Local tests only
include!("cases/p0069.rs");
