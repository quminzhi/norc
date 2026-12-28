// 251. Flatten 2D Vector (Medium)
// https://leetcode.com/problems/flatten-2d-vector/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Implement Vector2D for a sequence of integer rows, some possibly empty. next returns the
// next value in row-major order. has_next reports whether a value remains without consuming
// it. Calls to next are valid. Avoid eagerly copying the flattened data.

#[cfg(not(feature = "reference"))]
struct Vector2D {}
#[cfg(not(feature = "reference"))]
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
#[cfg(feature = "reference")]
include!("../solutions/p0251.rs");

fn check(rows: Vec<Vec<i32>>, expected: &[i32]) {
    let mut it = Vector2D::new(rows);
    for &x in expected {
        assert!(it.has_next());
        assert!(it.has_next());
        assert_eq!(it.next(), x);
    }
    assert!(!it.has_next());
    assert!(!it.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0251")]
fn empty_rows() {
    check(vec![], &[]);
    check(vec![vec![], vec![], vec![]], &[]);
    check(vec![vec![], vec![3], vec![]], &[3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0251")]
fn mixed_rows() {
    check(vec![vec![1, 2], vec![3], vec![4]], &[1, 2, 3, 4]);
    check(vec![vec![-1], vec![], vec![-1, 0], vec![]], &[-1, -1, 0]);
    let mut it = Vector2D::new(vec![vec![8], vec![], vec![5]]);
    assert_eq!(it.next(), 8);
    assert_eq!(it.next(), 5);
    assert!(!it.has_next());
}
