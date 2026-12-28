// 164. Maximum Gap
// Idea: Use the rounded-up average gap as bucket width. The largest gap must cross two nonempty buckets.
// Time: O(n). Space: O(n).

impl Solution {
    pub fn maximum_gap(nums: Vec<i32>) -> i32 {
        if nums.len() < 2 {
            return 0;
        }
        let min = *nums.iter().min().unwrap();
        let max = *nums.iter().max().unwrap();
        if min == max {
            return 0;
        }
        let range = (max - min) as usize;
        let width = range.div_ceil(nums.len() - 1);
        let mut buckets = vec![(i32::MAX, i32::MIN); range / width + 1];
        for value in nums {
            let bucket = &mut buckets[(value - min) as usize / width];
            bucket.0 = bucket.0.min(value);
            bucket.1 = bucket.1.max(value);
        }
        let mut previous = min;
        let mut best = 0;
        for (lo, hi) in buckets {
            if lo > hi {
                continue;
            }
            best = best.max(lo - previous);
            previous = hi;
        }
        best
    }
}
