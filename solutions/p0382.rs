// 382. Linked List Random Node
// Idea: Store one value per node, preserving duplicates. A uniform random index gives every
// original node the same weight.
// Time: O(n) construction and expected O(1) per draw. Space: O(n).

struct Solution {
    values: Vec<i32>,
}
impl Solution {
    fn new(mut head: Option<Box<ListNode>>) -> Self {
        let mut values = Vec::new();
        while let Some(node) = head {
            values.push(node.val);
            head = node.next;
        }
        Self { values }
    }
    fn get_random(&self) -> i32 {
        self.get_random_with(draw)
    }
    fn get_random_with(&self, choose: impl FnOnce(usize) -> usize) -> i32 {
        self.values[choose(self.values.len())]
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
    fn repeated_values_keep_one_slot_per_node() {
        let head = [5, 7, 5]
            .into_iter()
            .fold(None, |next, val| Some(Box::new(ListNode { val, next })));
        let sampler = Solution::new(head);
        let mut picks = [0, 1, 2].map(|slot| {
            sampler.get_random_with(|bound| {
                assert_eq!(bound, 3);
                slot
            })
        });
        picks.sort_unstable();
        assert_eq!(picks, [5, 5, 7]);
    }
}
