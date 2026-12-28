// 276. Paint Fence
// Idea: The last run has length one or two. Append either length in a different color to a
// shorter valid fence.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn num_ways(n: i32, k: i32) -> i32 {
        if n == 1 {
            return k;
        }
        if k == 1 {
            return i32::from(n == 2);
        }
        let (mut prev, mut count) = (k, k * k);
        for _ in 3..=n {
            (prev, count) = (count, (prev + count) * (k - 1));
        }
        count
    }
}
