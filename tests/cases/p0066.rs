struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0066")]
fn no_carry() {
    assert_eq!(Solution::plus_one(vec![1, 2, 3]), vec![1, 2, 4]);
    assert_eq!(Solution::plus_one(vec![4, 3, 2, 1]), vec![4, 3, 2, 2]);
    assert_eq!(Solution::plus_one(vec![1]), vec![2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0066")]
fn carry_across_digits() {
    assert_eq!(Solution::plus_one(vec![7, 9]), vec![8, 0]);
    assert_eq!(Solution::plus_one(vec![1, 0, 9, 9]), vec![1, 1, 0, 0]);
    assert_eq!(Solution::plus_one(vec![1, 9, 8]), vec![1, 9, 9]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0066")]
fn requires_an_extra_digit() {
    assert_eq!(Solution::plus_one(vec![9]), vec![1, 0]);
    assert_eq!(Solution::plus_one(vec![9, 9, 9]), vec![1, 0, 0, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0066")]
fn overflows_machine_integers() {
    let mut expected = vec![0; 101];
    expected[0] = 1;
    assert_eq!(Solution::plus_one(vec![9; 100]), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0066")]
fn every_length_of_carry_into_a_hundred_digit_input() {
    for trailing in 0..100 {
        let mut digits = vec![9; 100];
        let index = 99 - trailing;
        digits[index] = 4;
        let mut expected = digits.clone();
        expected[index] = 5;
        expected[index + 1..].fill(0);
        assert_eq!(Solution::plus_one(digits), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0066")]
fn small_decimal_inputs_match_native_addition() {
    fn digits(n: i32) -> Vec<i32> {
        n.to_string().bytes().map(|b| i32::from(b - b'0')).collect()
    }
    for n in 1..=1_000 {
        assert_eq!(Solution::plus_one(digits(n)), digits(n + 1), "{n}");
    }
}
