struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn ordinary_products() {
    assert_eq!(Solution::multiply("2".to_owned(), "3".to_owned()), "6");
    assert_eq!(
        Solution::multiply("123".to_owned(), "456".to_owned()),
        "56088"
    );
    assert_eq!(
        Solution::multiply("12".to_owned(), "105".to_owned()),
        "1260"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn zero_and_identity() {
    assert_eq!(Solution::multiply("0".to_owned(), "0".to_owned()), "0");
    assert_eq!(Solution::multiply("0".to_owned(), "738".to_owned()), "0");
    assert_eq!(
        Solution::multiply("5678".to_owned(), "1".to_owned()),
        "5678"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn carry_chains() {
    assert_eq!(Solution::multiply("99".to_owned(), "99".to_owned()), "9801");
    assert_eq!(
        Solution::multiply("123456789".to_owned(), "987654321".to_owned()),
        "121932631112635269"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn full_length_operands() {
    let a = "9".repeat(200);
    let b = format!("1{}", "0".repeat(199));
    let expected = format!("{a}{}", "0".repeat(199));
    assert_eq!(Solution::multiply(a, b), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn squares_just_below_a_power_of_ten() {
    // (10^n - 1)^2 has n-1 nines, one eight, n-1 zeroes and one one.
    for digits in [1, 3, 11, 101, 200] {
        let nines = "9".repeat(digits);
        let expected = format!("{}8{}1", "9".repeat(digits - 1), "0".repeat(digits - 1));
        assert_eq!(Solution::multiply(nines.clone(), nines), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0043")]
fn zeroes_between_and_after_significant_digits() {
    for a in [1_u64, 9, 10, 101, 1_000_000_000, 1_000_000_001] {
        for b in [0_u64, 4, 10, 1_001, 90_090, 999_999_999] {
            assert_eq!(
                Solution::multiply(a.to_string(), b.to_string()),
                (a * b).to_string(),
                "{a} * {b}"
            );
        }
    }
}
