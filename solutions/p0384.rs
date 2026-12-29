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
        self.shuffle_with(draw)
    }
    fn shuffle_with(&self, mut choose: impl FnMut(usize) -> usize) -> Vec<i32> {
        let mut result = self.reset();
        for i in (1..result.len()).rev() {
            result.swap(i, choose(i + 1));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sequence_of_choices_gives_a_different_permutation() {
        let s = Solution::new(vec![1, 2, 3]);
        let mut seen = std::collections::BTreeSet::new();
        for first in 0..3 {
            for second in 0..2 {
                let mut choices = [(3, first), (2, second)].into_iter();
                let mut result = s.shuffle_with(|bound| {
                    let (expected, index) = choices.next().unwrap();
                    assert_eq!(bound, expected);
                    index
                });
                assert_eq!(choices.next(), None);
                assert!(seen.insert(result.clone()));
                result.sort_unstable();
                assert_eq!(result, [1, 2, 3]);
            }
        }
        assert_eq!(s.reset(), [1, 2, 3]);
    }
}
