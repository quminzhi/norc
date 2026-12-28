// 377. Combination Sum IV
// Idea: Count sequences by their last element, starting with the empty sequence. Saturate
// unreachable intermediate counts to avoid overflow. A saturated count cannot contribute to a
// final result that fits in i32.
// Time: O(n * target). Space: O(target).

impl Solution {
    pub fn combination_sum4(nums: Vec<i32>, target: i32) -> i32 {
        let mut ways = vec![0_i32; target as usize + 1];
        ways[0] = 1;
        for sum in 1..=target {
            for &x in &nums {
                if x <= sum {
                    ways[sum as usize] =
                        ways[sum as usize].saturating_add(ways[(sum - x) as usize]);
                }
            }
        }
        ways[target as usize]
    }
}
