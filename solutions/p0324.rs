// 324. Wiggle Sort II
// Idea: Partition around the median in virtual order, visiting odd slots before even ones so
// peaks get the largest values.
// Time: O(n). Space: O(1).

#[allow(clippy::ptr_arg)]
impl Solution {
    pub fn wiggle_sort(nums: &mut Vec<i32>) {
        let n = nums.len();
        let median = *nums.select_nth_unstable(n / 2).1;
        let slot = |i: usize| (2 * i + 1) % (n | 1);
        let (mut high, mut scan, mut low) = (0, 0, n);
        while scan < low {
            match nums[slot(scan)].cmp(&median) {
                std::cmp::Ordering::Greater => {
                    nums.swap(slot(scan), slot(high));
                    scan += 1;
                    high += 1;
                }
                std::cmp::Ordering::Less => {
                    low -= 1;
                    nums.swap(slot(scan), slot(low));
                }
                std::cmp::Ordering::Equal => scan += 1,
            }
        }
    }
}
