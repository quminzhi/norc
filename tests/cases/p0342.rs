struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0342")]
fn powers() {
    assert!(Solution::is_power_of_four(1));
    assert!(Solution::is_power_of_four(4));
    assert!(Solution::is_power_of_four(16));
    assert!(Solution::is_power_of_four(1073741824));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0342")]
fn reject_nonpowers() {
    assert!(!Solution::is_power_of_four(0));
    assert!(!Solution::is_power_of_four(-4));
    assert!(!Solution::is_power_of_four(8));
    assert!(!Solution::is_power_of_four(12));
    assert!(!Solution::is_power_of_four(i32::MAX));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0342")]
fn single_bits_must_have_even_exponents() {
    for bit in 0..=30 {
        let value = 1 << bit;
        assert_eq!(Solution::is_power_of_four(value), bit % 2 == 0, "bit={bit}");
        assert!(!Solution::is_power_of_four(-value));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0342")]
fn adjacent_values_and_mixed_bits() {
    for exponent in 1..=15 {
        let power = 4i32.pow(exponent);
        assert!(!Solution::is_power_of_four(power - 1));
        assert!(!Solution::is_power_of_four(power + 1));
    }
    for value in [i32::MIN, 0x5555_5555, 0x4000_0004, 0x1000_0100, 20] {
        assert!(!Solution::is_power_of_four(value));
    }
}
