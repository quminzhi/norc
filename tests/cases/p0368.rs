struct Solution;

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
