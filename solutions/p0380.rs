// 380. Insert Delete GetRandom O(1)
// Idea: Map each value to its slot in a dense vector. Fill a removed slot with the last
// element and update its index. Sample a uniform slot with rejection sampling.
// Time: O(1) expected amortized per operation. Space: O(n).

use std::collections::HashMap;
struct RandomizedSet {
    values: Vec<i32>,
    positions: HashMap<i32, usize>,
}
impl RandomizedSet {
    fn new() -> Self {
        Self {
            values: Vec::new(),
            positions: HashMap::new(),
        }
    }
    fn insert(&mut self, val: i32) -> bool {
        if self.positions.contains_key(&val) {
            return false;
        }
        self.positions.insert(val, self.values.len());
        self.values.push(val);
        true
    }
    fn remove(&mut self, val: i32) -> bool {
        let Some(i) = self.positions.remove(&val) else {
            return false;
        };
        self.values.swap_remove(i);
        if let Some(&moved) = self.values.get(i) {
            self.positions.insert(moved, i);
        }
        true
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
    fn each_remaining_value_has_one_slot() {
        let mut set = RandomizedSet::new();
        for value in [4, 5, 6, 7] {
            set.insert(value);
        }
        assert!(set.remove(5));
        let mut picks = [0, 1, 2].map(|slot| {
            set.get_random_with(|bound| {
                assert_eq!(bound, 3);
                slot
            })
        });
        picks.sort_unstable();
        assert_eq!(picks, [4, 6, 7]);
    }
}
