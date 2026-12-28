// 264. Ugly Number II
// Idea: Merge the three sorted streams of prior values multiplied by 2, 3 and 5. Advance all
// streams tied at the minimum.
// Time: O(n). Space: O(n).

impl Solution {
    pub fn nth_ugly_number(n: i32) -> i32 {
        let mut nums = vec![1_i64];
        let (mut i, mut j, mut k) = (0, 0, 0);
        while nums.len() < n as usize {
            let next = (2 * nums[i]).min(3 * nums[j]).min(5 * nums[k]);
            nums.push(next);
            if 2 * nums[i] == next {
                i += 1;
            }
            if 3 * nums[j] == next {
                j += 1;
            }
            if 5 * nums[k] == next {
                k += 1;
            }
        }
        nums[nums.len() - 1] as i32
    }
}
