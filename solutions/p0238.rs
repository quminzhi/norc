// 238. Product of Array Except Self
// Idea: Store the product strictly to each position's left, then multiply by a running
// product from its right.
// Time: O(n). Space: O(1) beyond output.

impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut products = vec![1; nums.len()];
        let mut prefix = 1;
        for (slot, &x) in products.iter_mut().zip(&nums) {
            *slot = prefix;
            prefix *= x;
        }
        let mut suffix = 1;
        for (slot, &x) in products.iter_mut().zip(&nums).rev() {
            *slot *= suffix;
            suffix *= x;
        }
        products
    }
}
