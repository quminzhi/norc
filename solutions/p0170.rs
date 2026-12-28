// 170. Two Sum III - Data structure design
// Idea: Count stored values and test complements. Using the same number twice requires two copies.
// Time: O(1) expected add, O(u) expected find. Space: O(u) for u distinct values.

use std::collections::HashMap;

struct TwoSum {
    counts: HashMap<i32, usize>,
}
impl TwoSum {
    fn new() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }

    fn add(&mut self, number: i32) {
        *self.counts.entry(number).or_default() += 1;
    }

    fn find(&self, value: i32) -> bool {
        self.counts.iter().any(|(&n, &count)| {
            let Some(other) = value.checked_sub(n) else {
                return false;
            };
            if n == other {
                count >= 2
            } else {
                self.counts.contains_key(&other)
            }
        })
    }
}
