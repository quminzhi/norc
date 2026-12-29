struct Solution;

#[track_caller]
fn check(rows: &[&str], expected: i32) {
    let grid = rows.iter().map(|s| s.chars().collect()).collect();
    assert_eq!(Solution::max_killed_enemies(grid), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0361")]
fn segments_and_walls() {
    check(&["0E00", "E0WE", "0E00"], 3);
    check(&["E0EWE"], 2);
    check(&["E", "W", "0", "E"], 1);
    check(&["0E0", "E0E", "0E0"], 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0361")]
fn no_targets_or_placement() {
    check(&["EWE"], 0);
    check(&["000", "WWW"], 0);
    check(&["0"], 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0361")]
fn walls_hide_enemies_in_each_direction() {
    check(&["EWE0EEWEE"], 3);
    check(&["E", "W", "E", "0", "E", "W", "E"], 2);
    check(&["EEEEE", "EEWEE", "EW0WE", "EEWEE", "EEEEE"], 0);
    check(&["EEEEE", "EEEEE", "EE0EE", "EEEEE", "EEEEE"], 8);
    check(&["EEWEE", "0EWE0", "WE0EW"], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0361")]
fn count_visible_enemies_on_all_two_by_three_boards() {
    // Count a target only if every cell between it and the bomb is clear of walls.
    for mut code in 0..3_usize.pow(6) {
        let mut grid = vec![vec!['0'; 3]; 2];
        for cell in grid.iter_mut().flatten() {
            *cell = ['0', 'W', 'E'][code % 3];
            code /= 3;
        }
        let mut best = 0;
        for r in 0..2 {
            for c in 0..3 {
                if grid[r][c] != '0' {
                    continue;
                }
                let mut hits = i32::from(grid[1 - r][c] == 'E');
                for j in 0..3 {
                    if grid[r][j] == 'E' && !grid[r][c.min(j)..=c.max(j)].contains(&'W') {
                        hits += 1;
                    }
                }
                best = best.max(hits);
            }
        }
        assert_eq!(Solution::max_killed_enemies(grid.clone()), best, "{grid:?}");
    }
}
