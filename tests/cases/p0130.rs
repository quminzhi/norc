struct Solution;

#[track_caller]
fn check(input: &[&str], expected: &[&str]) {
    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|s| s.chars().collect()).collect()
    }
    let mut board = grid(input);
    Solution::solve(&mut board);
    assert_eq!(board, grid(expected), "initial board: {input:?}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0130")]
fn surrounded_and_border_regions() {
    check(
        &["XXXX", "XOOX", "XXOX", "XOXX"],
        &["XXXX", "XXXX", "XXXX", "XOXX"],
    );
    check(
        &["OOOOO", "OXXXO", "OXOXO", "OXXXO", "OOOOO"],
        &["OOOOO", "OXXXO", "OXXXO", "OXXXO", "OOOOO"],
    );
    check(&["XXX", "XXX", "XXX"], &["XXX", "XXX", "XXX"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0130")]
fn paths_can_turn_but_not_cross_diagonals() {
    check(&["OXX", "XOX", "XXO"], &["OXX", "XXX", "XXO"]);
    let winding = ["XXOXX", "XXOOX", "XOOOX", "XOXXX", "XXXXX"];
    check(&winding, &winding);
    let all_open = ["OOOO", "OOOO", "OOOO"];
    check(&all_open, &all_open);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0130")]
fn narrow_boards_are_all_border() {
    check(&["O"], &["O"]);
    check(&["XOOOX"], &["XOOOX"]);
    check(&["X", "O", "X"], &["X", "O", "X"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0130")]
fn every_three_by_four_board_has_only_two_interior_cells() {
    for mask in 0..1 << 12 {
        let mut board = vec![vec!['X'; 4]; 3];
        for (i, cell) in board.iter_mut().flatten().enumerate() {
            if mask & (1 << i) != 0 {
                *cell = 'O';
            }
        }
        let mut expected = board.clone();
        let left = board[1][1] == 'O' && [board[0][1], board[1][0], board[2][1]].contains(&'O');
        let right = board[1][2] == 'O' && [board[0][2], board[1][3], board[2][2]].contains(&'O');
        // If either interior O touches a safe edge, both interior O cells are safe.
        if !left && !right {
            expected[1][1] = 'X';
            expected[1][2] = 'X';
        }
        Solution::solve(&mut board);
        assert_eq!(board, expected, "mask={mask:012b}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0130")]
fn a_single_border_opening_protects_the_whole_interior() {
    let mut board = vec![vec!['X'; 200]; 200];
    for row in &mut board[1..199] {
        row[1..199].fill('O');
    }
    let mut closed = board.clone();
    Solution::solve(&mut closed);
    assert!(closed == vec![vec!['X'; 200]; 200], "sealed interior");
    for (row, col) in [(0, 1), (199, 198), (33, 0), (179, 199)] {
        let mut open = board.clone();
        open[row][col] = 'O';
        let expected = open.clone();
        Solution::solve(&mut open);
        assert!(open == expected, "opening ({row}, {col})");
    }
}
