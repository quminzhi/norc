mod judge {
    use std::cell::Cell;
    pub struct Solution {
        n: i32,
        first: i32,
        calls: Cell<u32>,
    }
    impl Solution {
        pub fn new(n: i32, first: i32) -> Self {
            Self {
                n,
                first,
                calls: Cell::new(0),
            }
        }
        #[allow(non_snake_case)]
        pub fn isBadVersion(&self, version: i32) -> bool {
            assert!((1..=self.n).contains(&version));
            self.calls.set(self.calls.get() + 1);
            assert!(self.calls.get() <= 64, "too many oracle calls");
            version >= self.first
        }
    }
}
use judge::Solution;

#[track_caller]
fn check(n: i32, first: i32) {
    let versions = Solution::new(n, first);
    assert_eq!(versions.first_bad_version(n), first, "n={n}, first={first}");
    assert!(versions.isBadVersion(first));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0278")]
fn transition_inside_range() {
    check(5, 4);
    check(6, 3);
    check(10, 9);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0278")]
fn first_last_and_large_version_numbers() {
    check(1, 1);
    check(20, 1);
    check(20, 20);
    check(i32::MAX, i32::MAX - 5);
    check(i32::MAX, i32::MAX);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0278")]
fn every_transition_in_short_histories() {
    for n in 2..=64 {
        for first in 1..=n {
            check(n, first);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0278")]
fn transitions_around_the_large_midpoint() {
    for first in [
        1,
        2,
        1_073_741_823,
        1_073_741_824,
        1_073_741_825,
        i32::MAX - 1,
    ] {
        check(i32::MAX, first);
    }
    check(2_000_000_000, 1_999_999_999);
}
