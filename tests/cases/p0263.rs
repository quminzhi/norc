struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0263")]
fn factors() {
    assert!(Solution::is_ugly(1));
    assert!(Solution::is_ugly(6));
    assert!(!Solution::is_ugly(14));
    assert!(Solution::is_ugly(25));
    assert!(!Solution::is_ugly(49));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0263")]
fn limits() {
    assert!(!Solution::is_ugly(0));
    assert!(!Solution::is_ugly(-6));
    assert!(!Solution::is_ugly(-2147483648));
    assert!(Solution::is_ugly(1073741824));
    assert!(!Solution::is_ugly(2147483647));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0263")]
fn powers_and_a_single_forbidden_factor() {
    for base in [2, 3, 5] {
        let mut n = base;
        while n <= i32::MAX / 7 {
            assert!(Solution::is_ugly(n));
            assert!(!Solution::is_ugly(n * 7));
            assert!(!Solution::is_ugly(-n));
            n *= base;
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0263")]
fn compare_with_all_small_products_of_allowed_primes() {
    let mut products = std::collections::BTreeSet::new();
    for a in 0..=10 {
        for b in 0..=6 {
            for c in 0..=4 {
                products.insert(2i32.pow(a) * 3i32.pow(b) * 5i32.pow(c));
            }
        }
    }
    for n in 1..=1024 {
        assert_eq!(Solution::is_ugly(n), products.contains(&n), "{n}");
    }
}
