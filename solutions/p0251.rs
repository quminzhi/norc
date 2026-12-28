// 251. Flatten 2D Vector
// Idea: Flatten owned row iterators lazily. A peekable adapter caches at most one element
// across repeated availability checks.
// Time: O(rows + elements + calls) for a full traversal. Space: O(1) beyond the input.

struct Vector2D {
    iter: std::iter::Peekable<std::iter::Flatten<std::vec::IntoIter<Vec<i32>>>>,
}
impl Vector2D {
    fn new(rows: Vec<Vec<i32>>) -> Self {
        Self {
            iter: rows.into_iter().flatten().peekable(),
        }
    }
    fn next(&mut self) -> i32 {
        self.iter.next().unwrap()
    }
    fn has_next(&mut self) -> bool {
        self.iter.peek().is_some()
    }
}
