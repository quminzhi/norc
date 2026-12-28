// 207. Course Schedule (Medium)
// https://leetcode.com/problems/course-schedule/
//
// Courses have ids 0 through num_courses - 1. Each pair [a, b] requires finishing b before a.
// There are 1 to 2,000 courses and all pairs are distinct. Can all courses be finished?

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0207.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0207")]
fn acyclic() {
    assert!(Solution::can_finish(1, vec![]));
    assert!(Solution::can_finish(2, vec![vec![1, 0]]));
    assert!(Solution::can_finish(
        5,
        vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0207")]
fn cycles() {
    assert!(!Solution::can_finish(2, vec![vec![0, 1], vec![1, 0]]));
    assert!(!Solution::can_finish(
        4,
        vec![vec![2, 1], vec![3, 2], vec![1, 3]]
    ));
    assert!(!Solution::can_finish(1, vec![vec![0, 0]]));
}
