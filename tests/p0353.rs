// 353. Design Snake Game (Medium)
// https://leetcode.com/problems/design-snake-game/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// A snake starts at row 0, column 0 with length one on a width by height board. Each turn
// moves its head one cell in U, D, L or R. Eating the next food [row, column] keeps the tail
// and earns one point. Otherwise the tail leaves before collision detection. Food appears in
// order, never on the snake. Return the score after each turn or -1 on hitting a wall or the
// remaining body. Stop after a collision.

#[cfg(not(feature = "reference"))]
struct SnakeGame {}
#[cfg(not(feature = "reference"))]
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
#[cfg(feature = "reference")]
include!("../solutions/p0353.rs");

fn play(w: i32, h: i32, food: Vec<Vec<i32>>, turns: &str, expected: &[i32]) {
    let mut game = SnakeGame::new(w, h, food);
    let actual = turns.chars().map(|d| game.step(d)).collect::<Vec<_>>();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0353")]
fn score_and_walls() {
    play(
        3,
        2,
        vec![vec![1, 2], vec![0, 1]],
        "RDRULU",
        &[0, 0, 1, 1, 2, -1],
    );
    play(1, 1, vec![], "D", &[-1]);
    play(3, 1, vec![], "RRL", &[0, 0, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0353")]
fn tail_moves_before_collision() {
    play(
        2,
        2,
        vec![vec![0, 1], vec![1, 1], vec![1, 0]],
        "RDLUR",
        &[1, 2, 3, 3, 3],
    );
    play(
        3,
        2,
        vec![vec![0, 1], vec![0, 2], vec![1, 2]],
        "RRDU",
        &[1, 2, 3, -1],
    );
    play(1, 3, vec![vec![1, 0]], "DDU", &[1, 1, 1]);
}
