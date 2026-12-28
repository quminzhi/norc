// 146. LRU Cache (Medium)
// https://leetcode.com/problems/lru-cache/
//
// Build a cache with room for a fixed positive number of keys. A successful get returns the
// stored value and makes the key most recently used. A miss returns -1 without changing the
// order. put inserts or updates a key and marks it as most recently used. When a new key
// would exceed capacity, evict the least recently used key. Both operations must take O(1)
// time on average. Capacity is at most 3,000, keys are between 0 and 10,000, and values are
// between 0 and 100,000.

#[cfg(not(feature = "reference"))]
struct LRUCache {}

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl LRUCache {
    fn new(capacity: i32) -> Self {
        todo!()
    }
    fn get(&mut self, key: i32) -> i32 {
        todo!()
    }
    fn put(&mut self, key: i32, value: i32) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0146.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0146")]
fn successful_reads_refresh_recency() {
    let mut cache = LRUCache::new(2);
    cache.put(1, 1);
    cache.put(2, 2);
    assert_eq!(cache.get(1), 1);
    cache.put(3, 3);
    assert_eq!(cache.get(2), -1);
    cache.put(4, 4);
    assert_eq!(cache.get(1), -1);
    assert_eq!(cache.get(3), 3);
    assert_eq!(cache.get(4), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0146")]
fn overwrite_refreshes_without_growing() {
    let mut cache = LRUCache::new(2);
    cache.put(1, 10);
    cache.put(2, 20);
    cache.put(1, 11);
    cache.put(3, 30);
    assert_eq!(cache.get(2), -1);
    assert_eq!(cache.get(1), 11);
    assert_eq!(cache.get(3), 30);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0146")]
fn single_slot_handles_updates_and_reinsertions() {
    let mut cache = LRUCache::new(1);
    assert_eq!(cache.get(0), -1);
    cache.put(0, 0);
    assert_eq!(cache.get(0), 0);
    cache.put(0, 9);
    assert_eq!(cache.get(0), 9);
    cache.put(10000, 100000);
    assert_eq!(cache.get(0), -1);
    assert_eq!(cache.get(10000), 100000);
    cache.put(0, 13);
    assert_eq!(cache.get(0), 13);
    assert_eq!(cache.get(10000), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0146")]
fn a_miss_does_not_change_recency() {
    let mut cache = LRUCache::new(2);
    cache.put(1, 10);
    cache.put(2, 20);
    assert_eq!(cache.get(99), -1);
    cache.put(3, 30);
    assert_eq!(cache.get(1), -1);
    assert_eq!(cache.get(2), 20);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0146")]
fn reads_can_promote_a_middle_key() {
    let mut cache = LRUCache::new(3);
    cache.put(1, 1);
    cache.put(2, 2);
    cache.put(3, 3);
    assert_eq!(cache.get(2), 2);
    assert_eq!(cache.get(2), 2);
    cache.put(4, 4);
    cache.put(5, 5);
    assert_eq!(cache.get(1), -1);
    assert_eq!(cache.get(3), -1);
    assert_eq!(cache.get(2), 2);
}
