// 341. Flatten Nested List Iterator (Medium)
// https://leetcode.com/problems/flatten-nested-list-iterator/
//
// Implement a left-to-right iterator over arbitrarily nested integer lists. Ignore empty
// sublists. Each call to next consumes exactly one integer. has_next indicates whether
// another integer remains without consuming it. Every next call is valid.

struct NestedIterator {}
#[allow(unused_variables)]
impl NestedIterator {
    fn new(nested_list: Vec<NestedInteger>) -> Self {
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
include!("cases/p0341.rs");
