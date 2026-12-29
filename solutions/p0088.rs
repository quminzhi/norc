// 88. Merge Sorted Array
// Idea: Write the largest remaining value from the back so unread entries of nums1 stay intact.
// Time: O(m + n). Space: O(1).
// Rust focus: The caller retains both vectors. The nonnegative lengths convert to usize for indexing.

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {
        let (mut i, mut j) = (m as usize, n as usize);
        while j > 0 {
            let dest = i + j - 1;
            if i > 0 && nums1[i - 1] > nums2[j - 1] {
                i -= 1;
                nums1[dest] = nums1[i];
            } else {
                j -= 1;
                nums1[dest] = nums2[j];
            }
        }
    }
}
