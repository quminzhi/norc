// 15. 3Sum
// Idea: Sort, fix the smallest value and scan inward, skipping equal values after every match.
// Time: O(n^2). Space: O(log n) auxiliary for sorting.

impl Solution {
    pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort_unstable();
        let mut triples = Vec::new();
        for (i, &a) in nums.iter().enumerate() {
            if a > 0 {
                break;
            }
            if i > 0 && nums[i - 1] == a {
                continue;
            }
            let (mut l, mut r) = (i + 1, nums.len() - 1);
            while l < r {
                let (b, c) = (nums[l], nums[r]);
                match (a + b + c).cmp(&0) {
                    std::cmp::Ordering::Less => l += 1,
                    std::cmp::Ordering::Greater => r -= 1,
                    std::cmp::Ordering::Equal => {
                        triples.push(vec![a, b, c]);
                        while l < r && nums[l] == b {
                            l += 1;
                        }
                        while l < r && nums[r] == c {
                            r -= 1;
                        }
                    }
                }
            }
        }
        triples
    }
}
