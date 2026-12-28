// 398. Random Pick Index
// Idea: Index every occurrence by value, then sample a uniform position in the target's index
// list.
// Time: O(n) expected construction, expected O(1) per pick. Space: O(n).

use std::collections::HashMap;
struct Solution {
    indices: HashMap<i32, Vec<i32>>,
}
impl Solution {
    fn new(nums: Vec<i32>) -> Self {
        let mut indices = HashMap::<i32, Vec<i32>>::new();
        for (i, x) in nums.into_iter().enumerate() {
            indices.entry(x).or_default().push(i as i32);
        }
        Self { indices }
    }
    fn pick(&self, target: i32) -> i32 {
        let positions = &self.indices[&target];
        positions[draw(positions.len())]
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
