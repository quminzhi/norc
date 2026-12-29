#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0398")]
fn unique_positions() {
    let s = Solution::new(vec![1, 2, 3, 3, 3]);
    assert_eq!(s.pick(1), 0);
    assert_eq!(s.pick(2), 1);
    assert_eq!(Solution::new(vec![-1]).pick(-1), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0398")]
fn duplicate_positions() {
    use std::collections::BTreeSet;

    let s = Solution::new(vec![0, -5, 0, -5, 0, 9]);
    let mut zeros = BTreeSet::new();
    let mut negatives = BTreeSet::new();
    for _ in 0..256 {
        zeros.insert(s.pick(0));
        negatives.insert(s.pick(-5));
        assert_eq!(s.pick(9), 5);
    }
    assert_eq!(zeros, BTreeSet::from([0, 2, 4]));
    assert_eq!(negatives, BTreeSet::from([1, 3]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0398")]
fn large_and_negative_targets_use_original_indices() {
    let nums = vec![i32::MAX, -1, 0, i32::MIN, -1, 0, i32::MAX];
    let picker = Solution::new(nums.clone());
    for &target in &nums {
        for _ in 0..32 {
            let pos = picker.pick(target);
            assert!(pos >= 0);
            assert_eq!(nums.get(pos as usize), Some(&target));
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0398")]
fn isolated_target_at_either_end_of_a_long_run() {
    for pos in [0, 1, 511, 1023, 2047] {
        let mut values = vec![2; 2048];
        values[pos] = 42;
        let picker = Solution::new(values);
        for _ in 0..8 {
            assert_eq!(picker.pick(42), pos as i32);
            let other = picker.pick(2);
            assert!((0..2048).contains(&other) && other != pos as i32);
        }
    }
}
