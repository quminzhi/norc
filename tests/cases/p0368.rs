struct Solution;

#[track_caller]
fn check(input: Vec<i32>, size: usize) {
    let mut chosen = Solution::largest_divisible_subset(input.clone());
    assert_eq!(chosen.len(), size);
    chosen.sort_unstable();
    for (i, &v) in chosen.iter().enumerate() {
        assert!(input.contains(&v));
        for &u in &chosen[..i] {
            assert!(u != v && v % u == 0);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0368")]
fn several_optima() {
    check(vec![1, 2, 3], 2);
    check(vec![5, 7, 11, 13], 1);
    check(vec![2, 4, 3, 9, 8, 27], 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0368")]
fn nested_divisors() {
    check(vec![8, 1, 2, 4], 4);
    check(vec![4], 1);
    check(vec![2, 3, 6, 12, 24, 7], 4);
    check(vec![10, 5, 1000, 1, 50], 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0368")]
fn competing_chains_with_a_shared_top() {
    check(vec![12, 1, 18, 6, 9, 36, 3, 2], 5);
    check(vec![4, 7, 28, 5, 140, 10], 3);
    check(vec![7, 14, 8, 2, 16, 3, 4], 4);
    check((0..=30).rev().map(|i| 1 << i).collect(), 31);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0368")]
fn small_subsets_match_exhaustive_pairwise_divisibility() {
    let values = [12, 2, 3, 8, 9, 24, 1];
    for mask in 1..(1 << values.len()) {
        let select = |bits: usize| {
            values
                .iter()
                .enumerate()
                .filter_map(|(i, &x)| (bits & (1 << i) != 0).then_some(x))
                .collect::<Vec<i32>>()
        };
        let mut best = 0;
        let mut sub = mask;
        while sub != 0 {
            let group = select(sub);
            if group
                .iter()
                .all(|&x| group.iter().all(|&y| x % y == 0 || y % x == 0))
            {
                best = best.max(group.len());
            }
            sub = (sub - 1) & mask;
        }
        check(select(mask), best);
    }
}
