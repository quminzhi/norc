// 350. Intersection of Two Arrays II
// Idea: Count the copies available in the shorter array. Spend one copy per match while
// scanning the longer array.
// Time: O(n + m) expected. Space: O(min(n,m)) excluding output.
// Rust focus: The entry API yields a mutable reference to a count, even for a newly inserted key.

impl Solution {
    pub fn intersect(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        let (small, large) = if nums1.len() < nums2.len() {
            (nums1, nums2)
        } else {
            (nums2, nums1)
        };
        let mut stock = std::collections::HashMap::new();
        for x in small {
            *stock.entry(x).or_insert(0) += 1;
        }
        let mut output = vec![];
        for x in large {
            if let Some(count) = stock.get_mut(&x) {
                if *count > 0 {
                    output.push(x);
                    *count -= 1;
                }
            }
        }
        output
    }
}
