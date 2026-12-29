struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn numeric_instead_of_lexical() {
    assert_eq!(Solution::compare_version("1.2".into(), "1.10".into()), -1);
    assert_eq!(Solution::compare_version("1.101".into(), "1.20".into()), 1);
    assert_eq!(
        Solution::compare_version("1.2147483647".into(), "1.1".into()),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn zeros_are_not_significant() {
    assert_eq!(Solution::compare_version("1.01".into(), "1.001".into()), 0);
    assert_eq!(Solution::compare_version("1.0".into(), "1.0.0.0".into()), 0);
    assert_eq!(Solution::compare_version("000".into(), "0.0.00".into()), 0);
    assert_eq!(Solution::compare_version("2".into(), "02".into()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn first_difference_wins() {
    assert_eq!(Solution::compare_version("0.1".into(), "1.0".into()), -1);
    assert_eq!(Solution::compare_version("1.0.0.1".into(), "1".into()), 1);
    assert_eq!(Solution::compare_version("4".into(), "4.0.01".into()), -1);
    assert_eq!(
        Solution::compare_version("3.0".into(), "2.999.999".into()),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn reversing_the_arguments_reverses_the_order() {
    for (a, b, expected) in [
        ("1.02.0003", "1.2.3.0", 0),
        ("1.0.10", "1.0.0100", -1),
        ("2.0000.001", "2.0", 1),
        ("001.09.000", "1.09.0.1", -1),
        ("0.2147483647", "0.2147483646", 1),
        ("2147483647.0", "2147483647", 0),
    ] {
        assert_eq!(
            Solution::compare_version(a.into(), b.into()),
            expected,
            "{a} vs {b}"
        );
        assert_eq!(
            Solution::compare_version(b.into(), a.into()),
            -expected,
            "{b} vs {a}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn long_zero_runs_and_a_late_nonzero_revision() {
    let base = "0.".repeat(49);
    for (tail, expected) in [("00", 0), ("01", 1), ("99", 1)] {
        assert_eq!(
            Solution::compare_version(format!("{base}{tail}"), "0".into()),
            expected
        );
    }
    let padded = format!("{}7", "0".repeat(99));
    assert_eq!(Solution::compare_version(padded, "7".into()), 0);
}
