// 170. Two Sum III - Data structure design (Easy)
// https://leetcode.com/problems/two-sum-iii-data-structure-design/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Start with an empty collection of integers. add stores one occurrence of a number. find
// returns whether two distinct stored occurrences sum to its argument, without removing them.
// The same value may be used twice only if added at least twice. Stored numbers lie between
// -100,000 and 100,000. The target may be any signed 32-bit integer. There are at most 10,000
// calls.

#[cfg(not(feature = "reference"))]
struct TwoSum {}

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl TwoSum {
    fn new() -> Self {
        todo!()
    }
    fn add(&mut self, number: i32) {
        todo!()
    }
    fn find(&self, value: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0170.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0170")]
fn empty_and_singleton() {
    let mut nums = TwoSum::new();
    assert!(!nums.find(0));
    nums.add(3);
    assert!(!nums.find(6));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0170")]
fn multiple_distinct_pairs() {
    let mut nums = TwoSum::new();
    for x in [1, 3, 5] {
        nums.add(x);
    }
    assert!(nums.find(4));
    assert!(nums.find(6));
    assert!(!nums.find(7));
    assert!(nums.find(8));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0170")]
fn duplicate_value_needs_two_insertions() {
    let mut nums = TwoSum::new();
    nums.add(0);
    nums.add(-1);
    assert!(!nums.find(0));
    nums.add(0);
    assert!(nums.find(0));
    assert!(nums.find(-1));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0170")]
fn successful_search_does_not_consume_elements() {
    let mut nums = TwoSum::new();
    nums.add(-5);
    nums.add(2);
    assert!(nums.find(-3));
    assert!(nums.find(-3));
    nums.add(5);
    assert!(nums.find(0));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0170")]
fn extreme_targets_should_not_overflow() {
    let mut nums = TwoSum::new();
    nums.add(100000);
    nums.add(-100000);
    assert!(nums.find(0));
    assert!(!nums.find(i32::MIN));
    assert!(!nums.find(i32::MAX));
}
