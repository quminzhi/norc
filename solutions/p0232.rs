// 232. Implement Queue using Stacks
// Idea: Move all incoming items to the outgoing stack only when it is empty. Each item
// crosses stacks exactly once.
// Time: O(1) amortized per operation, O(n) worst-case transfer. Space: O(n).
// Rust focus: peek needs &mut self because a read can change the internal representation.

struct MyQueue {
    incoming: Vec<i32>,
    outgoing: Vec<i32>,
}
impl MyQueue {
    fn new() -> Self {
        Self {
            incoming: vec![],
            outgoing: vec![],
        }
    }
    fn push(&mut self, x: i32) {
        self.incoming.push(x);
    }
    fn refill(&mut self) {
        if self.outgoing.is_empty() {
            while let Some(x) = self.incoming.pop() {
                self.outgoing.push(x);
            }
        }
    }
    fn pop(&mut self) -> i32 {
        self.refill();
        self.outgoing.pop().unwrap()
    }
    fn peek(&mut self) -> i32 {
        self.refill();
        *self.outgoing.last().unwrap()
    }
    fn empty(&self) -> bool {
        self.incoming.is_empty() && self.outgoing.is_empty()
    }
}
