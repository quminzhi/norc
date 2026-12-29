struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0351")]
fn short_paths() {
    assert_eq!(Solution::number_of_patterns(1, 1), 9);
    assert_eq!(Solution::number_of_patterns(1, 2), 65);
    assert_eq!(Solution::number_of_patterns(2, 2), 56);
    assert_eq!(Solution::number_of_patterns(3, 3), 320);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0351")]
fn longer_paths() {
    assert_eq!(Solution::number_of_patterns(4, 4), 1624);
    assert_eq!(Solution::number_of_patterns(9, 9), 140704);
    assert_eq!(Solution::number_of_patterns(1, 9), 389497);
    assert_eq!(Solution::number_of_patterns(4, 9), 389112);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0351")]
fn every_middle_length_count() {
    for (length, count) in [(5, 7152), (6, 26016), (7, 72912), (8, 140704)] {
        assert_eq!(
            Solution::number_of_patterns(length, length),
            count,
            "length {length}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0351")]
fn bounded_ranges_include_both_endpoints() {
    for (lo, hi, total) in [
        (2, 4, 2000),
        (3, 5, 9096),
        (4, 6, 34792),
        (6, 7, 98928),
        (8, 9, 281408),
    ] {
        assert_eq!(Solution::number_of_patterns(lo, hi), total, "{lo}..={hi}");
    }
}
