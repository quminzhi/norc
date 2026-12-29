struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn examples() {
    assert_eq!(Solution::unique_paths(3, 7), 28);
    assert_eq!(Solution::unique_paths(3, 2), 3);
    assert_eq!(Solution::unique_paths(2, 3), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn one_possible_path() {
    assert_eq!(Solution::unique_paths(1, 1), 1);
    assert_eq!(Solution::unique_paths(100, 1), 1);
    assert_eq!(Solution::unique_paths(1, 100), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn larger_grids() {
    assert_eq!(Solution::unique_paths(7, 7), 924);
    assert_eq!(Solution::unique_paths(17, 18), 1166803110);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn counts_near_the_promised_upper_bound() {
    for (m, n, expected) in [
        (69, 8, 1_984_829_850),
        (34, 11, 1_917_334_783),
        (51, 9, 1_916_797_311),
        (20, 16, 1_855_967_520),
        (26, 13, 1_852_482_996),
    ] {
        assert_eq!(Solution::unique_paths(m, n), expected);
        assert_eq!(Solution::unique_paths(n, m), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn adding_top_and_left_counts_on_small_grids() {
    let mut counts = [1; 12];
    for m in 1..=12 {
        for n in 1..=12 {
            if m > 1 && n > 1 {
                counts[n - 1] += counts[n - 2];
            }
            assert_eq!(
                Solution::unique_paths(m, n as i32),
                counts[n - 1],
                "{m} x {n}"
            );
        }
    }
}
