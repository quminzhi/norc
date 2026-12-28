// 277. Find the Celebrity (Medium)
// https://leetcode.com/problems/find-the-celebrity/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Among n people numbered 0 to n-1, a celebrity is known by every other person and knows none
// of them. Use only self.knows(a,b), which reports whether a knows b. Return the celebrity
// index or -1. Ignore self-knowledge. Aim for linear calls.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_celebrity(&self, n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0277.rs");

mod judge {
    pub struct Solution(Vec<String>);
    impl Solution {
        pub fn new(rows: &[&str]) -> Self {
            Self(rows.iter().map(|s| s.to_string()).collect())
        }
        pub fn knows(&self, a: i32, b: i32) -> bool {
            self.0[a as usize].as_bytes()[b as usize] == b'1'
        }
    }
}
use judge::Solution;

fn check(rows: &[&str], want: i32) {
    let party = Solution::new(rows);
    assert_eq!(party.knows(0, 1), rows[0].as_bytes()[1] == b'1');
    assert_eq!(party.find_celebrity(rows.len() as i32), want);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0277")]
fn candidate_positions() {
    check(&["11", "01"], 1);
    check(&["100", "110", "101"], 0);
    check(&["101", "111", "001"], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0277")]
fn partial_matches() {
    check(&["10", "01"], -1);
    check(&["11", "11"], -1);
    check(&["110", "010", "001"], -1);
    check(&["110", "011", "101"], -1);
}
