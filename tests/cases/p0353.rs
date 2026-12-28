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
