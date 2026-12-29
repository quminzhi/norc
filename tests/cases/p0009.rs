struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0009")]
fn odd_and_even_lengths() {
    assert!(Solution::is_palindrome(121));
    assert!(Solution::is_palindrome(1221));
    assert!(!Solution::is_palindrome(1231));
    assert!(Solution::is_palindrome(2_147_447_412));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0009")]
fn signs_and_zeroes() {
    assert!(!Solution::is_palindrome(-121));
    assert!(Solution::is_palindrome(0));
    assert!(!Solution::is_palindrome(10));
    assert!(Solution::is_palindrome(1001));
    assert!(!Solution::is_palindrome(i32::MIN));
    assert!(!Solution::is_palindrome(i32::MAX));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0009")]
fn mirrored_zeroes_and_one_digit_near_misses() {
    for n in [1, 9, 11, 101, 100_001, 1_000_000_001, 2_000_000_002] {
        assert!(Solution::is_palindrome(n), "{n}");
        assert!(!Solution::is_palindrome(-n), "{n}");
    }
    for n in [1010, 10_011, 1_000_010_001, 2_147_447_411] {
        assert!(!Solution::is_palindrome(n), "{n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0009")]
fn compare_small_integers_with_their_decimal_text() {
    for n in -20..=2_500 {
        let text = n.to_string();
        assert_eq!(
            Solution::is_palindrome(n),
            text.bytes().eq(text.bytes().rev()),
            "{n}"
        );
    }
}
