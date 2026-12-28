// 378. Kth Smallest Element in a Sorted Matrix
// Idea: Binary search the smallest threshold covering k entries. As rows increase, their
// counts at or below a fixed threshold can only shrink.
// Time: O(n log(R+1)) for n rows and value range size R. Space: O(1).

impl Solution {
    pub fn kth_smallest(matrix: Vec<Vec<i32>>, k: i32) -> i32 {
        let n = matrix.len();
        let (mut low, mut high) = (matrix[0][0], matrix[n - 1][n - 1]);
        while low < high {
            let mid = low + (high - low) / 2;
            let mut width = n;
            let mut count = 0;
            for row in &matrix {
                while width > 0 && row[width - 1] > mid {
                    width -= 1;
                }
                count += width;
            }
            if count >= k as usize {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        low
    }
}
