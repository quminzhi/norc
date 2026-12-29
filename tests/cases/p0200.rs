struct Solution;

#[track_caller]
fn check(rows: &[&str], expected: i32) {
    let grid = rows.iter().map(|s| s.chars().collect()).collect();
    assert_eq!(Solution::num_islands(grid), expected, "grid {rows:?}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0200")]
fn components_and_narrow_bridges() {
    check(&["11110", "11010", "11000", "00000"], 1);
    check(&["11000", "11000", "00100", "00011"], 3);
    check(&["10101", "11111", "10101"], 1);
    check(&["11111", "10001", "10101", "10001", "11111"], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0200")]
fn diagonals_and_single_dimensions() {
    check(&["1"], 1);
    check(&["0"], 0);
    check(&["000", "000"], 0);
    check(&["101", "010", "101"], 5);
    check(&["101101"], 3);
    check(&["1", "0", "0", "1", "1"], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0200")]
fn largest_checkerboard() {
    let grid = (0..300)
        .map(|row| {
            (0..300)
                .map(|col| if (row + col) % 2 == 0 { '1' } else { '0' })
                .collect()
        })
        .collect();
    assert_eq!(Solution::num_islands(grid), 45_000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0200")]
fn thin_snakes_turn_at_alternating_edges() {
    for (rows, cols) in [(3, 29), (11, 4), (27, 80), (299, 300)] {
        let mut grid = vec![vec!['1'; cols]; rows];
        for r in (1..rows).step_by(2) {
            grid[r].fill('0');
            grid[r][if r % 4 == 1 { 0 } else { cols - 1 }] = '1';
        }
        assert_eq!(Solution::num_islands(grid), 1, "{rows} x {cols}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0200")]
fn separated_strips_and_a_solid_grid() {
    check(&["11111", "00000", "11111", "00000", "11111"], 3);
    check(&["1010101", "1010101", "1010101"], 4);
    check(&["01010", "10101", "11111"], 3);
    check(&["1001", "1101", "0101", "1010"], 4);
    assert_eq!(Solution::num_islands(vec![vec!['1'; 300]; 300]), 1);
}
