// 251. Flatten 2D Vector (Medium)
// https://leetcode.com/problems/flatten-2d-vector/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Implement Vector2D for a sequence of integer rows, some possibly empty. next returns the
// next value in row-major order. has_next reports whether a value remains without consuming
// it. Calls to next are valid. Avoid eagerly copying the flattened data.

struct Vector2D {}
#[allow(unused_variables)]
impl Vector2D {
    fn new(rows: Vec<Vec<i32>>) -> Self {
        todo!()
    }
    fn next(&mut self) -> i32 {
        todo!()
    }
    fn has_next(&mut self) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0251.rs");
