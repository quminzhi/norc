// 146. LRU Cache
// Idea: Store recency links as indices into a fixed-capacity arena. Hash keys to slots and reuse the oldest slot.
// Time: O(1) expected per get or put. Space: O(capacity).
// Rust focus: A slot index survives Vec reallocation. Reusing the slot requires updating the map.

use std::collections::HashMap;

struct Entry {
    key: i32,
    value: i32,
    older: Option<usize>,
    newer: Option<usize>,
}

struct LRUCache {
    capacity: usize,
    slots: Vec<Entry>,
    index: HashMap<i32, usize>,
    oldest: Option<usize>,
    newest: Option<usize>,
}

impl LRUCache {
    fn new(capacity: i32) -> Self {
        Self {
            capacity: capacity as usize,
            slots: Vec::new(),
            index: HashMap::new(),
            oldest: None,
            newest: None,
        }
    }

    fn promote(&mut self, i: usize) {
        if self.newest == Some(i) {
            return;
        }
        let (older, newer) = (self.slots[i].older, self.slots[i].newer);
        if let Some(prev) = older {
            self.slots[prev].newer = newer;
        } else if self.oldest == Some(i) {
            self.oldest = newer;
        }
        if let Some(next) = newer {
            self.slots[next].older = older;
        }
        self.slots[i].older = self.newest;
        self.slots[i].newer = None;
        if let Some(last) = self.newest {
            self.slots[last].newer = Some(i);
        } else {
            self.oldest = Some(i);
        }
        self.newest = Some(i);
    }

    fn get(&mut self, key: i32) -> i32 {
        let Some(&i) = self.index.get(&key) else {
            return -1;
        };
        self.promote(i);
        self.slots[i].value
    }

    fn put(&mut self, key: i32, value: i32) {
        let i = if let Some(&i) = self.index.get(&key) {
            i
        } else if self.slots.len() == self.capacity {
            let i = self.oldest.unwrap();
            self.index.remove(&self.slots[i].key);
            self.slots[i].key = key;
            i
        } else {
            self.slots.push(Entry {
                key,
                value,
                older: None,
                newer: None,
            });
            self.slots.len() - 1
        };
        self.index.insert(key, i);
        self.slots[i].value = value;
        self.promote(i);
    }
}
