// 281. Zigzag Iterator
// Idea: Keep two owning iterators. Swap their roles after each call, falling back to the
// other iterator if the current one is exhausted.
// Time: O(1) per operation. Space: O(1) beyond the input storage.

struct ZigzagIterator {
    a: std::vec::IntoIter<i32>,
    b: std::vec::IntoIter<i32>,
}
impl ZigzagIterator {
    fn new(v1: Vec<i32>, v2: Vec<i32>) -> Self {
        Self {
            a: v1.into_iter(),
            b: v2.into_iter(),
        }
    }
    fn next(&mut self) -> i32 {
        let v = self.a.next().or_else(|| self.b.next()).unwrap();
        std::mem::swap(&mut self.a, &mut self.b);
        v
    }
    fn has_next(&self) -> bool {
        self.a.len() > 0 || self.b.len() > 0
    }
}
