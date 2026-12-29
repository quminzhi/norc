// 281. Zigzag Iterator (Medium)
// https://leetcode.com/problems/zigzag-iterator/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Iterate two integer vectors alternately, starting with the first. Skip an exhausted vector
// and preserve the order within each. has_next must not consume elements. next is called only
// while values remain.

struct ZigzagIterator {}
#[allow(unused_variables)]
impl ZigzagIterator {
    fn new(v1: Vec<i32>, v2: Vec<i32>) -> Self {
        todo!()
    }
    fn next(&mut self) -> i32 {
        todo!()
    }
    fn has_next(&self) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0281.rs");
