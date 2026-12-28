// 334. Increasing Triplet Subsequence
// Idea: Track the smallest ending value for subsequences of lengths one and two. A larger
// value completes a triplet.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn increasing_triplet(nums: Vec<i32>) -> bool {
        let (mut first, mut second) = (i32::MAX, i32::MAX);
        for x in nums {
            if x <= first {
                first = x;
            } else if x <= second {
                second = x;
            } else {
                return true;
            }
        }
        false
    }
}
