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
