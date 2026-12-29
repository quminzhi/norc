struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0326")]
fn powers() {
    assert!(Solution::is_power_of_three(1));
    assert!(Solution::is_power_of_three(3));
    assert!(Solution::is_power_of_three(27));
    assert!(Solution::is_power_of_three(1162261467));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0326")]
fn nonpowers() {
    assert!(!Solution::is_power_of_three(0));
    assert!(!Solution::is_power_of_three(-3));
    assert!(!Solution::is_power_of_three(45));
    assert!(!Solution::is_power_of_three(i32::MAX));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0326")]
fn neighbors_of_every_positive_power() {
    for exponent in 1..=19 {
        let value = 3i32.pow(exponent);
        assert!(Solution::is_power_of_three(value), "{value}");
        assert!(!Solution::is_power_of_three(value - 1));
        assert!(!Solution::is_power_of_three(value + 1));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0326")]
fn negative_powers_and_extra_factors() {
    for value in [
        i32::MIN,
        -1,
        -9,
        -81,
        -1_162_261_467,
        6,
        18,
        54,
        1215,
        3i32.pow(18) * 5,
    ] {
        assert!(!Solution::is_power_of_three(value), "{value}");
    }
}
