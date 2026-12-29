struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0204")]
fn below_the_first_primes() {
    assert_eq!(Solution::count_primes(0), 0);
    assert_eq!(Solution::count_primes(1), 0);
    assert_eq!(Solution::count_primes(2), 0);
    assert_eq!(Solution::count_primes(3), 1);
    assert_eq!(Solution::count_primes(4), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0204")]
fn exclusive_bound() {
    assert_eq!(Solution::count_primes(10), 4);
    assert_eq!(Solution::count_primes(11), 4);
    assert_eq!(Solution::count_primes(12), 5);
    assert_eq!(Solution::count_primes(100), 25);
    assert_eq!(Solution::count_primes(10000), 1229);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0204")]
fn every_small_limit_matches_trial_division() {
    let mut count = 0;
    for n in 2..=256 {
        assert_eq!(Solution::count_primes(n), count, "limit {n}");
        if (2..n).all(|d| n % d != 0) {
            count += 1;
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0204")]
fn known_prime_counts_at_large_limits() {
    for (n, expected) in [(1000, 168), (100_000, 9592), (5_000_000, 348_513)] {
        assert_eq!(Solution::count_primes(n), expected, "limit {n}");
    }
}
