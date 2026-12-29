// 155. Min Stack
// Idea: Store the minimum through each stack position next to its value. Popping restores the previous minimum.
// Time: O(1) per operation, amortized for push. Space: O(n).
// Rust focus: last borrows the top pair. The closure pattern copies its minimum before push.

struct MinStack {
    stack: Vec<(i32, i32)>,
}
impl MinStack {
    fn new() -> Self {
        Self { stack: Vec::new() }
    }

    fn push(&mut self, value: i32) {
        let minimum = self.stack.last().map_or(value, |&(_, m)| m.min(value));
        self.stack.push((value, minimum));
    }

    fn pop(&mut self) {
        self.stack.pop();
    }

    fn top(&self) -> i32 {
        self.stack.last().unwrap().0
    }

    fn get_min(&self) -> i32 {
        self.stack.last().unwrap().1
    }
}
