// 275. H-Index II
// Idea: Binary-search the first suffix whose minimum citation count is at least its length.
// That longest qualifying suffix gives h.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn h_index(citations: Vec<i32>) -> i32 {
        let n = citations.len();
        let (mut low, mut high) = (0, n);
        while low < high {
            let mid = low + (high - low) / 2;
            if citations[mid] >= (n - mid) as i32 {
                high = mid
            } else {
                low = mid + 1
            }
        }
        (n - low) as i32
    }
}
