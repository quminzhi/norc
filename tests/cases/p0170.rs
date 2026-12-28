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
