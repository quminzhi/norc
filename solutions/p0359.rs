// 359. Logger Rate Limiter
// Idea: Cache the last successful timestamp per message. Update the cache only when printing.
// Time: O(L) expected per message of length L. Space: O(total length of distinct messages).

#[derive(Default)]
struct Logger {
    last: std::collections::HashMap<String, i32>,
}
impl Logger {
    fn new() -> Self {
        Self::default()
    }
    fn should_print_message(&mut self, timestamp: i32, message: String) -> bool {
        if self
            .last
            .get(&message)
            .is_some_and(|&last| timestamp - last < 10)
        {
            return false;
        }
        self.last.insert(message, timestamp);
        true
    }
}
