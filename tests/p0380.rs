// 380. Insert Delete GetRandom O(1) (Medium)
// https://leetcode.com/problems/insert-delete-getrandom-o1/
//
// Maintain a set of i32 values. insert and remove return whether they changed the set.
// get_random returns each currently stored value with equal probability and is called only on
// a nonempty set. All three operations should take constant average time.

#[cfg(not(feature = "reference"))]
struct RandomizedSet {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl RandomizedSet {
    fn new() -> Self {
        todo!()
    }
    fn insert(&mut self, val: i32) -> bool {
        todo!()
    }
    fn remove(&mut self, val: i32) -> bool {
        todo!()
    }
    fn get_random(&self) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0380.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0380")]
fn duplicate_insert_and_absent_remove() {
    let mut set = RandomizedSet::new();
    assert!(!set.remove(4));
    assert!(set.insert(4));
    assert!(!set.insert(4));
    assert_eq!(set.get_random(), 4);
    assert!(set.remove(4));
    assert!(!set.remove(4));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0380")]
fn deleting_middle_and_last_updates_membership() {
    let mut set = RandomizedSet::new();
    for x in [i32::MIN, 7, 0, i32::MAX] {
        assert!(set.insert(x));
    }
    assert!(set.remove(7));
    for _ in 0..50 {
        assert!([i32::MIN, 0, i32::MAX].contains(&set.get_random()));
    }
    assert!(set.remove(i32::MAX));
    assert!(set.remove(i32::MIN));
    assert_eq!(set.get_random(), 0);
    assert!(set.insert(7));
    assert!(set.remove(0));
    assert_eq!(set.get_random(), 7);
}
