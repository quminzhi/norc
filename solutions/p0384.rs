// 384. Shuffle an Array
// Idea: Apply Fisher-Yates to a fresh copy. At each step choose uniformly from the remaining
// prefix and fix the chosen element at its end.
// Time: O(n) per reset or expected O(n) per shuffle. Space: O(n) for the original plus O(n)
// output.

struct Solution {
    original: Vec<i32>,
}
impl Solution {
    fn new(nums: Vec<i32>) -> Self {
        Self { original: nums }
    }
    fn reset(&self) -> Vec<i32> {
        self.original.clone()
    }
    fn shuffle(&self) -> Vec<i32> {
        let mut result = self.reset();
        for i in (1..result.len()).rev() {
            result.swap(i, draw(i + 1));
        }
        result
    }
}

// Reject the short remainder of the u64 range before mapping to an index.
fn draw(n: usize) -> usize {
    use std::collections::hash_map::RandomState;
    use std::hash::BuildHasher;
    let bound = n as u64;
    let threshold = bound.wrapping_neg() % bound;
    loop {
        let sample = RandomState::new().hash_one(0_u8);
        if sample >= threshold {
            return (sample % bound) as usize;
        }
    }
}
