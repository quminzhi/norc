struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0313")]
fn several_primes() {
    assert_eq!(Solution::nth_super_ugly_number(12, vec![2, 7, 13, 19]), 32);
    assert_eq!(Solution::nth_super_ugly_number(10, vec![2, 3, 5]), 12);
    assert_eq!(Solution::nth_super_ugly_number(6, vec![2, 3]), 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0313")]
fn single_and_large_primes() {
    assert_eq!(Solution::nth_super_ugly_number(1, vec![2, 3, 5]), 1);
    assert_eq!(Solution::nth_super_ugly_number(5, vec![3]), 81);
    assert_eq!(Solution::nth_super_ugly_number(3, vec![991]), 982081);
    assert_eq!(Solution::nth_super_ugly_number(31, vec![2]), 1073741824);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0313")]
fn single_prime_powers_near_the_limit() {
    for (p, n, want) in [
        (2, 2, 2),
        (3, 20, 1_162_261_467),
        (7, 12, 1_977_326_743),
        (997, 4, 991_026_973),
        (13, 1, 1),
    ] {
        assert_eq!(Solution::nth_super_ugly_number(n, vec![p]), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0313")]
fn prime_factor_filter_counts_shared_products_once() {
    for primes in [vec![2, 3, 5], vec![2, 5, 11], vec![3, 5, 7, 13]] {
        let mut rank = 0;
        for n in 1..=500 {
            let mut rest = n;
            for p in &primes {
                while rest % p == 0 {
                    rest /= p;
                }
            }
            if rest == 1 {
                rank += 1;
                assert_eq!(
                    Solution::nth_super_ugly_number(rank, primes.clone()),
                    n,
                    "{primes:?}, rank={rank}"
                );
            }
        }
    }
}
