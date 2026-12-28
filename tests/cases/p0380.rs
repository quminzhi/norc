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
    use std::collections::BTreeSet;

    let mut set = RandomizedSet::new();
    for x in [i32::MIN, 7, 0, i32::MAX] {
        assert!(set.insert(x));
    }
    assert!(set.remove(7));
    // Sample coverage only. No particular order or exact frequency is required.
    let seen: BTreeSet<_> = (0..256).map(|_| set.get_random()).collect();
    assert_eq!(seen, BTreeSet::from([i32::MIN, 0, i32::MAX]));
    assert!(set.remove(i32::MAX));
    assert!(set.remove(i32::MIN));
    assert_eq!(set.get_random(), 0);
    assert!(set.insert(7));
    assert!(set.remove(0));
    assert_eq!(set.get_random(), 7);
}
