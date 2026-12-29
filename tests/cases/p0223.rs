struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0223")]
fn overlap_and_containment() {
    assert_eq!(Solution::compute_area(-3, 0, 3, 4, 0, -1, 9, 2), 45);
    assert_eq!(Solution::compute_area(-2, -2, 2, 2, -2, -2, 2, 2), 16);
    assert_eq!(Solution::compute_area(0, 0, 10, 10, 1, 1, 2, 2), 100);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0223")]
fn no_shared_area() {
    assert_eq!(Solution::compute_area(0, 0, 2, 2, 2, 1, 4, 3), 8);
    assert_eq!(Solution::compute_area(-4, -2, -2, 0, 0, 1, 1, 4), 7);
    assert_eq!(Solution::compute_area(0, 0, 0, 5, 0, 0, 2, 3), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0223")]
fn crossing_strips_corners_and_degenerate_rectangles() {
    for ([a, b, c, d, e, f, g, h], total) in [
        ([-5, -1, 5, 1, -1, -5, 1, 5], 36),
        ([0, 0, 1, 1, 1, 1, 3, 3], 5),
        ([0, 0, 4, 0, 1, -2, 1, 2], 0),
        ([-4, -3, -1, -1, -3, -2, 0, 0], 10),
        (
            [-10000, -10000, 0, 10000, 0, -10000, 10000, 10000],
            400_000_000,
        ),
    ] {
        assert_eq!(Solution::compute_area(a, b, c, d, e, f, g, h), total);
        assert_eq!(Solution::compute_area(e, f, g, h, a, b, c, d), total);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0223")]
fn count_unit_cells_for_every_relative_offset() {
    for x in -4..=4 {
        for y in -4..=4 {
            let mut cells = std::collections::BTreeSet::new();
            for (left, bottom, width, height) in [(-1, -1, 2, 3), (x, y, 3, 2)] {
                for col in left..left + width {
                    for row in bottom..bottom + height {
                        cells.insert((col, row));
                    }
                }
            }
            assert_eq!(
                Solution::compute_area(-1, -1, 1, 2, x, y, x + 3, y + 2),
                cells.len() as i32
            );
        }
    }
}
