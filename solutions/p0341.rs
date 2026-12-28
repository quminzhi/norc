// 341. Flatten Nested List Iterator
// Idea: Keep one iterator per open list. Prefetch one integer so repeated has_next calls do
// not advance the traversal.
// Time: O(n) total over n nested items and O(1) per has_next. Space: O(d) iterator frames
// beyond owned input for depth d.

struct NestedIterator {
    stack: Vec<std::vec::IntoIter<NestedInteger>>,
    ready: Option<i32>,
}
impl NestedIterator {
    fn new(nested_list: Vec<NestedInteger>) -> Self {
        let mut this = Self {
            stack: vec![nested_list.into_iter()],
            ready: None,
        };
        this.advance();
        this
    }
    fn advance(&mut self) {
        self.ready = None;
        while let Some(items) = self.stack.last_mut() {
            match items.next() {
                Some(NestedInteger::Int(v)) => {
                    self.ready = Some(v);
                    break;
                }
                Some(NestedInteger::List(items)) => self.stack.push(items.into_iter()),
                None => {
                    self.stack.pop();
                }
            }
        }
    }
    fn next(&mut self) -> i32 {
        let value = self.ready.expect("no next element");
        self.advance();
        value
    }
    fn has_next(&self) -> bool {
        self.ready.is_some()
    }
}
