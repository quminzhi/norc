// 169. Majority Element
// Idea: Cancel unlike pairs. A strict majority survives every cancellation.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let (mut candidate, mut balance) = (0, 0);
        for value in nums {
            if balance == 0 {
                candidate = value;
            }
            if value == candidate {
                balance += 1;
            } else {
                balance -= 1;
            }
        }
        candidate
    }
}
