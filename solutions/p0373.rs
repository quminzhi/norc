// 373. Find K Pairs with Smallest Sums
// Idea: Merge the first k sorted rows of the pair-sum grid. Pop the cheapest head and push
// the next pair from that row.
// Time: O(k log(min(k,m) + 1)) for m rows. Space: O(min(k,m)) excluding output.

impl Solution {
    pub fn k_smallest_pairs(nums1: Vec<i32>, nums2: Vec<i32>, k: i32) -> Vec<Vec<i32>> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let k = k as usize;
        let entry = |i: usize, j: usize| Reverse((i64::from(nums1[i]) + i64::from(nums2[j]), i, j));
        let mut heap: BinaryHeap<_> = (0..nums1.len().min(k)).map(|i| entry(i, 0)).collect();
        let mut result = Vec::with_capacity(k);
        for _ in 0..k {
            let Reverse((_, i, j)) = heap.pop().unwrap();
            result.push(vec![nums1[i], nums2[j]]);
            if j + 1 < nums2.len() {
                heap.push(entry(i, j + 1));
            }
        }
        result
    }
}
