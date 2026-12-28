// 349. Intersection of Two Arrays
// Idea: Store distinct values from the first array and remove each value when first matched
// in the second.
// Time: O(n + m) expected. Space: O(n) for n values in the first array.

impl Solution {
    pub fn intersection(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        let mut remaining: std::collections::HashSet<_> = nums1.into_iter().collect();
        nums2.into_iter().filter(|x| remaining.remove(x)).collect()
    }
}
