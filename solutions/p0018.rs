// 18. 4Sum
// Idea: Fix two distinct sorted positions, then use two pointers and a widened sum to avoid overflow.
// Time: O(n^3). Space: O(log n) auxiliary for sorting.

impl Solution {
    pub fn four_sum(mut nums: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        nums.sort_unstable();
        let mut out = Vec::new();
        let target = i64::from(target);
        for (i, &a) in nums.iter().enumerate() {
            if i > 0 && a == nums[i - 1] {
                continue;
            }
            for j in i + 1..nums.len() {
                let b = nums[j];
                if j > i + 1 && b == nums[j - 1] {
                    continue;
                }
                let (mut l, mut r) = (j + 1, nums.len() - 1);
                while l < r {
                    let (c, d) = (nums[l], nums[r]);
                    let sum = i64::from(a) + i64::from(b) + i64::from(c) + i64::from(d);
                    match sum.cmp(&target) {
                        std::cmp::Ordering::Less => l += 1,
                        std::cmp::Ordering::Greater => r -= 1,
                        std::cmp::Ordering::Equal => {
                            out.push(vec![a, b, c, d]);
                            while l < r && nums[l] == c {
                                l += 1;
                            }
                            while l < r && nums[r] == d {
                                r -= 1;
                            }
                        }
                    }
                }
            }
        }
        out
    }
}
