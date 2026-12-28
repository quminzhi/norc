// 346. Moving Average from Data Stream
// Idea: Maintain the current window as a queue and update a running sum when a value enters
// or leaves.
// Time: O(1) amortized per call. Space: O(size).

struct MovingAverage {
    size: usize,
    values: std::collections::VecDeque<i32>,
    sum: i64,
}
impl MovingAverage {
    fn new(size: i32) -> Self {
        Self {
            size: size as usize,
            values: std::collections::VecDeque::new(),
            sum: 0,
        }
    }
    fn next(&mut self, val: i32) -> f64 {
        if self.values.len() == self.size {
            self.sum -= i64::from(self.values.pop_front().unwrap());
        }
        self.values.push_back(val);
        self.sum += i64::from(val);
        self.sum as f64 / self.values.len() as f64
    }
}
