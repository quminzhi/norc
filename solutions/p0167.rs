// 167. Two Sum II - Input Array Is Sorted
// Idea: Move the lower endpoint inward when the sum is too small, or the upper one when too large.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        let (mut lo, mut hi) = (0, numbers.len() - 1);
        while lo < hi {
            match (numbers[lo] + numbers[hi]).cmp(&target) {
                std::cmp::Ordering::Less => lo += 1,
                std::cmp::Ordering::Greater => hi -= 1,
                std::cmp::Ordering::Equal => return vec![lo as i32 + 1, hi as i32 + 1],
            }
        }
        unreachable!("a pair is guaranteed")
    }
}
