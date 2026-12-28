// 278. First Bad Version (Easy)
// https://leetcode.com/problems/first-bad-version/
//
// Versions are numbered from 1 to n, where n can reach i32::MAX. At least one release is bad,
// and every later release is also bad. Find the first bad version using the fewest
// self.isBadVersion(version) calls possible.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0278.rs");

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

fn check(n: i32, first: i32) {
    let versions = Solution::new(n, first);
    assert_eq!(versions.first_bad_version(n), first);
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
