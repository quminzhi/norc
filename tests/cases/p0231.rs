struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0231")]
fn powers() {
    assert!(Solution::is_power_of_two(1));
    assert!(Solution::is_power_of_two(2));
    assert!(Solution::is_power_of_two(16));
    assert!(Solution::is_power_of_two(1073741824));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0231")]
fn nonpowers() {
    assert!(!Solution::is_power_of_two(0));
    assert!(!Solution::is_power_of_two(i32::MIN));
    assert!(!Solution::is_power_of_two(-2));
    assert!(!Solution::is_power_of_two(3));
    assert!(!Solution::is_power_of_two(i32::MAX));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0231")]
fn every_representable_power_and_its_neighbors() {
    for shift in 2..=30 {
        let power = 1 << shift;
        assert!(Solution::is_power_of_two(power));
        assert!(!Solution::is_power_of_two(power - 1));
        assert!(!Solution::is_power_of_two(power + 1));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0231")]
fn negative_powers_and_near_the_sign_bit() {
    for n in [-1, -4, -8, -1024, -(1 << 30), i32::MIN + 1, i32::MAX - 1] {
        assert!(!Solution::is_power_of_two(n), "{n}");
    }
}
