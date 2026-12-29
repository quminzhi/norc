// 146. LRU Cache (Medium)
// https://leetcode.com/problems/lru-cache/
//
// Build a cache with room for a fixed positive number of keys. A successful get returns the
// stored value and makes the key most recently used. A miss returns -1 without changing the
// order. put inserts or updates a key and marks it as most recently used. When a new key
// would exceed capacity, evict the least recently used key. Both operations must take O(1)
// time on average. Capacity is at most 3,000, keys are between 0 and 10,000, and values are
// between 0 and 100,000.

struct LRUCache {}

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
include!("cases/p0146.rs");
