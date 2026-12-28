// 284. Peeking Iterator
// Idea: Store the next element in a one-slot buffer. Only next advances the source and
// refills the buffer.
// Time: O(1) per operation. Space: O(1) beyond the input storage.

struct PeekingIterator {
    source: std::vec::IntoIter<i32>,
    item: Option<i32>,
}
impl PeekingIterator {
    fn new(mut source: std::vec::IntoIter<i32>) -> Self {
        let item = source.next();
        Self { source, item }
    }
    fn peek(&self) -> i32 {
        self.item.unwrap()
    }
    fn next(&mut self) -> i32 {
        let value = self.peek();
        self.item = self.source.next();
        value
    }
    fn has_next(&self) -> bool {
        self.item.is_some()
    }
}
