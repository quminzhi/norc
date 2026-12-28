// 374. Guess Number Higher or Lower (Easy)
// https://leetcode.com/problems/guess-number-higher-or-lower/
//
// A secret integer lies in the inclusive range 1..=n, where n is at most i32::MAX. Return it
// via the judge API guess(x). The reply is -1 for a guess that is too high, 1 for a guess
// that is too low, or 0 for a match. The local test double represents the API on the current
// thread. Use logarithmically many calls.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    #[allow(non_snake_case)]
    unsafe fn guessNumber(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0374.rs");

struct Solution;

use std::cell::Cell;
thread_local! {
    static SECRET: Cell<i32> = const { Cell::new(0) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
    static LIMIT: Cell<i32> = const { Cell::new(0) };
}

// Mirrors the judge-provided API. Initialize the secret and its valid range first.
#[cfg_attr(not(feature = "reference"), allow(dead_code))]
unsafe fn guess(num: i32) -> i32 {
    LIMIT.with(|n| assert!((1..=n.get()).contains(&num)));
    CALLS.with(|count| {
        count.set(count.get() + 1);
        assert!(count.get() <= 32, "too many calls");
    });
    SECRET.with(|secret| secret.get().cmp(&num) as i32)
}

fn check(n: i32, secret: i32) {
    LIMIT.with(|v| v.set(n));
    SECRET.with(|v| v.set(secret));
    CALLS.with(|v| v.set(0));
    // SAFETY: The test double is initialized and secret is in the requested interval.
    assert_eq!(unsafe { Solution::guessNumber(n) }, secret);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0374")]
fn both_ends_and_one_candidate() {
    check(1, 1);
    check(2, 1);
    check(2, 2);
    check(10, 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0374")]
fn avoid_midpoint_overflow() {
    check(i32::MAX, 1);
    check(i32::MAX, i32::MAX - 1);
    check(i32::MAX, i32::MAX);
}
