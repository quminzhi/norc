// 204. Count Primes (Medium)
// https://leetcode.com/problems/count-primes/
//
// Count prime integers strictly below n. A prime is greater than 1 and has no positive
// divisors except 1 and itself. The input lies between 0 and 5,000,000 inclusive.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn count_primes(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0204.rs");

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
