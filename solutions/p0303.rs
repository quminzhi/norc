// 303. Range Sum Query - Immutable
// Idea: Build a prefix array with a leading zero. Subtract the prefix before left from the
// one ending at right.
// Time: O(n) build, O(1) per query. Space: O(n).

struct NumArray {
    prefix: Vec<i32>,
}
impl NumArray {
    fn new(nums: Vec<i32>) -> Self {
        let mut prefix = vec![0];
        for x in nums {
            prefix.push(prefix.last().unwrap() + x);
        }
        Self { prefix }
    }
    fn sum_range(&self, left: i32, right: i32) -> i32 {
        self.prefix[right as usize + 1] - self.prefix[left as usize]
    }
}
