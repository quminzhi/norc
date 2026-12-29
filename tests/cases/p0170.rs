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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0170")]
fn every_query_after_each_insertion_matches_distinct_index_pairs() {
    let mut collection = TwoSum::new();
    let mut values = Vec::new();
    for x in [9, -3, 1, 2, -3, 9, 3, -7, 7, 0, 0] {
        collection.add(x);
        values.push(x);
        for target in -20..=20 {
            let expected = values
                .iter()
                .enumerate()
                .any(|(i, &a)| values[i + 1..].iter().any(|&b| a + b == target));
            assert_eq!(
                collection.find(target),
                expected,
                "{values:?}, target {target}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0170")]
fn boundary_sums_need_duplicate_insertions() {
    for x in [-100_000, 100_000] {
        let mut nums = TwoSum::new();
        nums.add(x);
        nums.add(-x);
        assert!(!nums.find(2 * x));
        nums.add(x);
        assert!(nums.find(2 * x));
        assert!(!nums.find(-2 * x));
        assert!(!nums.find(2 * x + x.signum()));
        assert!(nums.find(0));
    }
}
