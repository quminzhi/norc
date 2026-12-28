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
