// 382. Linked List Random Node (Medium)
// https://leetcode.com/problems/linked-list-random-node/
//
// Construct a sampler from a nonempty singly linked list. Each call to get_random must return
// a node value, giving each node the same chance independently of its position. Equal values
// on different nodes each contribute to the probability.

#[cfg(not(feature = "reference"))]
struct Solution {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    fn new(head: Option<Box<ListNode>>) -> Self {
        todo!()
    }
    fn get_random(&self) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0382.rs");

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0382")]
fn one_possible_value() {
    for values in [vec![0], vec![8, 8, 8], vec![-10_000]] {
        let s = Solution::new(list(&values));
        for _ in 0..5 {
            assert_eq!(s.get_random(), values[0]);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0382")]
fn results_belong_to_input() {
    for values in [vec![-5, 4, 6], vec![1, 1, 2, 1], vec![10_000, -10_000]] {
        let s = Solution::new(list(&values));
        for _ in 0..64 {
            assert!(values.contains(&s.get_random()));
        }
    }
}
