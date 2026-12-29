fn game(n: i32, moves: &[(i32, i32)], winner: i32) {
    let mut board = TicTacToe::new(n);
    for (i, &(r, c)) in moves.iter().enumerate() {
        let player = 1 + (i % 2) as i32;
        assert_eq!(
            board.play(r, c, player),
            if i + 1 == moves.len() { winner } else { 0 }
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0348")]
fn rows_and_columns() {
    game(
        3,
        &[(0, 0), (0, 2), (2, 2), (1, 1), (2, 0), (1, 0), (2, 1)],
        1,
    );
    game(2, &[(1, 1), (0, 0), (1, 0)], 1);
    game(3, &[(1, 1), (0, 1), (2, 1), (0, 0), (1, 0), (0, 2)], 2);
    game(3, &[(1, 2), (0, 0), (0, 1), (1, 0), (1, 1), (2, 0)], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0348")]
fn diagonal_wins_and_draw() {
    game(3, &[(0, 0), (1, 0), (1, 1), (2, 0), (2, 2)], 1);
    game(3, &[(0, 0), (2, 0), (1, 2), (1, 1), (1, 0), (0, 2)], 2);
    game(
        3,
        &[
            (0, 0),
            (0, 1),
            (0, 2),
            (1, 1),
            (1, 0),
            (1, 2),
            (2, 1),
            (2, 0),
            (2, 2),
        ],
        0,
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0348")]
fn all_winning_lines_on_the_smallest_board() {
    // In a 2 by 2 game any two squares form a line.
    let cells = [(0, 0), (0, 1), (1, 0), (1, 1)];
    for &a in &cells {
        for &b in &cells {
            for &c in &cells {
                if a != b && b != c && a != c {
                    game(2, &[a, b, c], 1);
                }
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0348")]
fn larger_boards_require_the_whole_line() {
    game(
        4,
        &[(0, 0), (0, 1), (2, 2), (0, 3), (1, 1), (3, 2), (3, 3)],
        1,
    );
    game(
        4,
        &[
            (0, 0),
            (1, 2),
            (3, 3),
            (0, 3),
            (1, 1),
            (2, 1),
            (2, 3),
            (3, 0),
        ],
        2,
    );
    game(
        5,
        &[
            (4, 0),
            (0, 0),
            (4, 2),
            (0, 1),
            (4, 3),
            (0, 2),
            (4, 4),
            (0, 3),
            (2, 1),
            (0, 4),
        ],
        2,
    );
}
