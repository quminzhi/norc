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
