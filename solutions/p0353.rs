// 353. Design Snake Game
// Idea: Update a deque of body cells and a membership set together. Remove a departing tail
// before checking the new head.
// Time: O(1) expected amortized per turn. Space: O(length) beyond the food input.

struct SnakeGame {
    width: i32,
    height: i32,
    food: Vec<Vec<i32>>,
    score: usize,
    body: std::collections::VecDeque<(i32, i32)>,
    occupied: std::collections::HashSet<(i32, i32)>,
}
impl SnakeGame {
    fn new(width: i32, height: i32, food: Vec<Vec<i32>>) -> Self {
        Self {
            width,
            height,
            food,
            score: 0,
            body: std::collections::VecDeque::from([(0, 0)]),
            occupied: std::collections::HashSet::from([(0, 0)]),
        }
    }
    fn step(&mut self, direction: char) -> i32 {
        let (r, c) = self.body[0];
        let head = match direction {
            'U' => (r - 1, c),
            'D' => (r + 1, c),
            'R' => (r, c + 1),
            'L' => (r, c - 1),
            _ => unreachable!(),
        };
        let (r, c) = head;
        if r < 0 || c < 0 || r >= self.height || c >= self.width {
            return -1;
        }
        if self
            .food
            .get(self.score)
            .is_some_and(|p| p[0] == r && p[1] == c)
        {
            self.score += 1;
        } else {
            self.occupied.remove(&self.body.pop_back().unwrap());
        }
        if !self.occupied.insert(head) {
            return -1;
        }
        self.body.push_front(head);
        self.score as i32
    }
}
