struct Solution;

fn valid(rows: [&str; 9]) -> bool {
    Solution::is_valid_sudoku(rows.into_iter().map(|s| s.chars().collect()).collect())
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0036")]
fn empty_partial_and_complete_boards() {
    assert!(valid(["........."; 9]));
    assert!(valid([
        "53..7....",
        "6..195...",
        ".98....6.",
        "8...6...3",
        "4..8.3..1",
        "7...2...6",
        ".6....28.",
        "...419..5",
        "....8..79",
    ]));
    assert!(valid([
        "534678912",
        "672195348",
        "198342567",
        "859761423",
        "426853791",
        "713924856",
        "961537284",
        "287419635",
        "345286179",
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0036")]
fn separate_row_column_and_box_violations() {
    for ((r, c), (other_r, other_c)) in [
        ((8, 0), (8, 8)),
        ((0, 8), (8, 8)),
        ((3, 3), (5, 5)),
        ((6, 6), (8, 8)),
    ] {
        let mut board = vec![vec!['.'; 9]; 9];
        board[r][c] = '9';
        board[other_r][other_c] = '9';
        assert!(
            !Solution::is_valid_sudoku(board),
            "conflict at ({r},{c}) and ({other_r},{other_c})"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0036")]
fn diagonal_repetition_across_boxes_is_allowed() {
    let mut board = vec![vec!['.'; 9]; 9];
    board[2][2] = '1';
    board[3][3] = '1';
    assert!(Solution::is_valid_sudoku(board));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0036")]
fn all_pairs_of_equal_digits_match_the_geometry() {
    for a in 0..81 {
        for b in a + 1..81 {
            let (r1, c1) = (a / 9, a % 9);
            let (r2, c2) = (b / 9, b % 9);
            let mut board = vec![vec!['.'; 9]; 9];
            board[r1][c1] = '5';
            board[r2][c2] = '5';
            let same_box = r1 / 3 == r2 / 3 && c1 / 3 == c2 / 3;
            assert_eq!(
                Solution::is_valid_sudoku(board),
                r1 != r2 && c1 != c2 && !same_box,
                "positions {a} and {b}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0036")]
fn unsolvable_without_duplicate_digits_is_still_valid() {
    // Row zero's missing digit is already present in the last column.
    for digit in '1'..='9' {
        let mut board = vec![vec!['.'; 9]; 9];
        for (c, d) in ('1'..='9').filter(|&d| d != digit).enumerate() {
            board[0][c] = d;
        }
        board[8][8] = digit;
        assert!(Solution::is_valid_sudoku(board));
    }
}
