// 375. Guess Number Higher or Lower II (Medium)
// https://leetcode.com/problems/guess-number-higher-or-lower-ii/
//
// A secret number is chosen from 1 through n, for n between 1 and 200. Each incorrect guess
// costs its numeric value and tells whether the secret is higher or lower. A correct guess is
// free. Find the minimum money needed to guarantee a win, even for the worst possible secret.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn get_money_amount(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0375.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0375")]
fn short_intervals() {
    assert_eq!(Solution::get_money_amount(1), 0);
    assert_eq!(Solution::get_money_amount(2), 1);
    assert_eq!(Solution::get_money_amount(3), 2);
    assert_eq!(Solution::get_money_amount(4), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0375")]
fn adversarial_secret() {
    assert_eq!(Solution::get_money_amount(5), 6);
    assert_eq!(Solution::get_money_amount(6), 8);
    assert_eq!(Solution::get_money_amount(7), 10);
    assert_eq!(Solution::get_money_amount(10), 16);
    assert_eq!(Solution::get_money_amount(200), 952);
}
