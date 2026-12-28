struct Solution;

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
