// 307. Range Sum Query - Mutable
// Idea: Build a Fenwick tree by forwarding each completed block to its parent. Apply the
// difference on replacement and subtract two prefix sums for a query.
// Time: O(n) build, O(log n) per operation. Space: O(n).

struct NumArray {
    values: Vec<i32>,
    bit: Vec<i32>,
}
impl NumArray {
    fn new(nums: Vec<i32>) -> Self {
        let mut bit = vec![0; nums.len() + 1];
        for i in 1..bit.len() {
            bit[i] += nums[i - 1];
            let parent = i + (i & i.wrapping_neg());
            if parent < bit.len() {
                bit[parent] += bit[i];
            }
        }
        Self { values: nums, bit }
    }
    fn update(&mut self, index: i32, val: i32) {
        let index = index as usize;
        let delta = val - self.values[index];
        self.values[index] = val;
        let mut i = index + 1;
        while i < self.bit.len() {
            self.bit[i] += delta;
            i += i & i.wrapping_neg();
        }
    }
    fn prefix(&self, mut len: usize) -> i32 {
        let mut sum = 0;
        while len > 0 {
            sum += self.bit[len];
            len &= len - 1;
        }
        sum
    }
    fn sum_range(&self, left: i32, right: i32) -> i32 {
        self.prefix(right as usize + 1) - self.prefix(left as usize)
    }
}
