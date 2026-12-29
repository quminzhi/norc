struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0213")]
fn circle_wraparound() {
    assert_eq!(Solution::rob(vec![2, 3, 2]), 3);
    assert_eq!(Solution::rob(vec![1, 2, 3, 1]), 4);
    assert_eq!(Solution::rob(vec![10, 1, 1, 10]), 11);
    assert_eq!(Solution::rob(vec![5, 1, 2, 6, 7]), 11);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0213")]
fn small_circles() {
    assert_eq!(Solution::rob(vec![0]), 0);
    assert_eq!(Solution::rob(vec![9]), 9);
    assert_eq!(Solution::rob(vec![7, 2]), 7);
    assert_eq!(Solution::rob(vec![1, 2, 3]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0213")]
fn both_ends_compete_with_interior_houses() {
    for (cash, want) in [
        (vec![1, 8], 8),
        (vec![0, 0, 0, 0], 0),
        (vec![3, 0, 0, 4], 4),
        (vec![8, 0, 7, 0, 1], 15),
        (vec![1, 0, 7, 0, 8], 15),
        (vec![1000; 99], 49000),
        (vec![1000; 100], 50000),
    ] {
        assert_eq!(Solution::rob(cash), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0213")]
fn short_circles_match_all_legal_subsets() {
    for n in 2..=7 {
        let subsets: Vec<_> = (0..1 << n)
            .filter(|mask| (0..n).all(|i| mask & (1 << i) == 0 || mask & (1 << ((i + 1) % n)) == 0))
            .collect();
        for bits in 0..1 << n {
            let cash: Vec<i32> = (0..n)
                .map(|i| if bits & (1 << i) == 0 { 1 } else { 5 })
                .collect();
            let best = subsets
                .iter()
                .map(|mask| {
                    (0..n)
                        .filter(|i| mask & (1 << i) != 0)
                        .map(|i| cash[i])
                        .sum::<i32>()
                })
                .max()
                .unwrap();
            assert_eq!(Solution::rob(cash.clone()), best, "{cash:?}");
        }
    }
}
