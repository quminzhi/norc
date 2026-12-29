// 353. Design Snake Game (Medium)
// https://leetcode.com/problems/design-snake-game/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// A snake starts at row 0, column 0 with length one on a width by height board. Each turn
// moves its head one cell in U, D, L or R. Eating the next food [row, column] keeps the tail
// and earns one point. Otherwise the tail leaves before collision detection. Food appears in
// order, never on the snake. Return the score after each turn or -1 on hitting a wall or the
// remaining body. Stop after a collision.

struct SnakeGame {}
#[allow(unused_variables)]
impl SnakeGame {
    fn new(width: i32, height: i32, food: Vec<Vec<i32>>) -> Self {
        todo!()
    }
    fn step(&mut self, direction: char) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0353.rs");
