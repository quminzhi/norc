// 225. Implement Stack using Queues
// Idea: Enqueue each new item, then cycle every older item to the back. The queue front
// always holds the stack top.
// Time: O(n) push, O(1) other operations. Space: O(n).
// Rust focus: pop_front returns an owned item, so its borrow ends before push_back.

struct MyStack {
    items: std::collections::VecDeque<i32>,
}
impl MyStack {
    fn new() -> Self {
        Self {
            items: std::collections::VecDeque::new(),
        }
    }
    fn push(&mut self, x: i32) {
        self.items.push_back(x);
        for _ in 1..self.items.len() {
            let old = self.items.pop_front().unwrap();
            self.items.push_back(old);
        }
    }
    fn pop(&mut self) -> i32 {
        self.items.pop_front().unwrap()
    }
    fn top(&self) -> i32 {
        self.items[0]
    }
    fn empty(&self) -> bool {
        self.items.is_empty()
    }
}
