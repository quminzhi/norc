struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0372")]
fn decimal_digits_and_zero_places() {
    assert_eq!(Solution::super_pow(2, vec![3]), 8);
    assert_eq!(Solution::super_pow(2, vec![1, 0]), 1024);
    assert_eq!(Solution::super_pow(2, vec![1, 0, 0]), 1178);
    assert_eq!(Solution::super_pow(5, vec![3, 0, 2]), 298);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0372")]
fn reduction_and_long_input() {
    assert_eq!(Solution::super_pow(1337, vec![9]), 0);
    assert_eq!(Solution::super_pow(i32::MAX, vec![2, 0, 0]), 1198);
    assert_eq!(Solution::super_pow(1, vec![9; 2000]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0372")]
fn small_exponents_by_repeated_multiplication() {
    for base in [1, 2, 7, 13, 191, 1336, 1337, 1338, i32::MAX] {
        let mut expected = 1_i64;
        for exponent in 1..=35 {
            expected = expected * i64::from(base) % 1337;
            let digits = exponent
                .to_string()
                .bytes()
                .map(|x| i32::from(x - b'0'))
                .collect();
            assert_eq!(
                Solution::super_pow(base, digits),
                expected as i32,
                "{base}^{exponent}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0372")]
fn long_exponents_with_trailing_zeroes() {
    let mut digits = vec![0; 2000];
    digits[0] = 8;
    for last in [0, 1, 2, 5, 8, 9] {
        digits[1999] = last;
        // 1336 is -1 modulo 1337. Only the last digit determines parity.
        let expected = if last % 2 == 0 { 1 } else { 1336 };
        assert_eq!(Solution::super_pow(1336, digits.clone()), expected);
    }
}
