// 287. Find the Duplicate Number
// Idea: Treat each value as the next index. The path from index zero enters a cycle at the
// duplicate. Use two speeds to meet, then walk in step from the meeting point and zero.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn find_duplicate(nums: Vec<i32>) -> i32 {
        let next = |i: usize| nums[i] as usize;
        let (mut slow, mut fast) = (next(0), next(next(0)));
        while slow != fast {
            slow = next(slow);
            fast = next(next(fast));
        }
        slow = 0;
        while slow != fast {
            slow = next(slow);
            fast = next(fast);
        }
        slow as i32
    }
}
