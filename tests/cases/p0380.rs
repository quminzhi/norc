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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0380")]
fn removing_swapped_values_and_reinserting_them() {
    let mut set = RandomizedSet::new();
    for start in [-50, 0, 100] {
        for v in start..start + 5 {
            assert!(set.insert(v));
        }
        for i in [1, 4, 0, 2] {
            assert!(set.remove(start + i));
            assert!(!set.remove(start + i));
        }
        assert_eq!(set.get_random(), start + 3);
        assert!(set.remove(start + 3));
        assert!(set.insert(start + 1));
        assert_eq!(set.get_random(), start + 1);
        assert!(set.remove(start + 1));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0380")]
fn mixed_updates_match_a_set_model() {
    let mut actual = RandomizedSet::new();
    let mut expected = std::collections::BTreeSet::new();
    for step in 0..300 {
        let v = (step * 7) % 23 - 11;
        if step % 5 < 3 {
            assert_eq!(actual.insert(v), expected.insert(v), "insert {v} at {step}");
        } else {
            assert_eq!(
                actual.remove(v),
                expected.remove(&v),
                "remove {v} at {step}"
            );
        }
        if !expected.is_empty() {
            assert!(expected.contains(&actual.get_random()));
        }
    }
}
