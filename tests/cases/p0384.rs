#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0384")]
fn one_element() {
    let s = Solution::new(vec![4]);
    assert_eq!(s.shuffle(), vec![4]);
    assert_eq!(s.reset(), vec![4]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0384")]
fn three_values_can_reach_all_six_orders() {
    let s = Solution::new(vec![1, 2, 3]);
    let mut seen = std::collections::BTreeSet::new();
    // The original order is a valid result too. Look for coverage across draws.
    for _ in 0..512 {
        let mut order = s.shuffle();
        seen.insert(order.clone());
        order.sort_unstable();
        assert_eq!(order, [1, 2, 3]);
    }
    assert_eq!(seen.len(), 6);
    assert_eq!(s.reset(), [1, 2, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0384")]
fn shuffles_preserve_all_values_and_reset_restores_order() {
    for values in [
        vec![1, 2],
        vec![3, 1, 2],
        vec![9, -5, 2, 7],
        vec![0, -2, -1, 8, 5, 4],
    ] {
        let s = Solution::new(values.clone());
        let mut expected = values.clone();
        expected.sort_unstable();
        assert_eq!(s.reset(), values);
        for _ in 0..24 {
            let mut result = s.shuffle();
            result.sort_unstable();
            assert_eq!(result, expected);
        }
        assert_eq!(s.reset(), values);
        assert_eq!(s.reset(), values);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0384")]
fn reset_and_shuffle_results_are_independent_copies() {
    let original = vec![10, 0, -1, 88, -100, 57];
    let sampler = Solution::new(original.clone());
    let mut saved = sampler.reset();
    saved[0] = 11;
    let mut shuffled = sampler.shuffle();
    shuffled.clear();
    assert_eq!(sampler.reset(), original);
    assert_eq!(saved[0], 11);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0384")]
fn larger_shuffles_remain_permutations_between_resets() {
    for n in [2, 3, 7, 32, 200] {
        let original: Vec<_> = (0..n).rev().map(|x| x - 100).collect();
        let sampler = Solution::new(original.clone());
        let mut expected = original.clone();
        expected.sort_unstable();
        for _ in 0..12 {
            let mut order = sampler.shuffle();
            order.sort_unstable();
            assert_eq!(order, expected);
            assert_eq!(sampler.reset(), original);
        }
    }
}
