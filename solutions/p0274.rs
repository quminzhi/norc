// 274. H-Index
// Idea: Bucket counts at n because the index cannot exceed the number of papers. Scan
// thresholds downward, accumulating qualifying papers.
// Time: O(n). Space: O(n).

impl Solution {
    pub fn h_index(citations: Vec<i32>) -> i32 {
        let n = citations.len();
        let mut counts = vec![0; n + 1];
        for count in citations {
            counts[n.min(count as usize)] += 1;
        }
        let mut papers = 0;
        for h in (1..=n).rev() {
            papers += counts[h];
            if papers >= h {
                return h as i32;
            }
        }
        0
    }
}
