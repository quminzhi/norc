struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0067")]
fn examples() {
    assert_eq!(Solution::add_binary("11".to_owned(), "1".to_owned()), "100");
    assert_eq!(
        Solution::add_binary("1010".to_owned(), "1011".to_owned()),
        "10101"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0067")]
fn zero_and_single_bits() {
    assert_eq!(Solution::add_binary("0".to_owned(), "0".to_owned()), "0");
    assert_eq!(
        Solution::add_binary("0".to_owned(), "101".to_owned()),
        "101"
    );
    assert_eq!(Solution::add_binary("1".to_owned(), "1".to_owned()), "10");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0067")]
fn different_lengths() {
    assert_eq!(
        Solution::add_binary("1".to_owned(), "11111".to_owned()),
        "100000"
    );
    assert_eq!(
        Solution::add_binary("10000".to_owned(), "10".to_owned()),
        "10010"
    );
    assert_eq!(
        Solution::add_binary("110".to_owned(), "11".to_owned()),
        "1001"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0067")]
fn full_length_carry_chain() {
    let expected = format!("1{}", "0".repeat(10_000));
    assert_eq!(
        Solution::add_binary("1".repeat(10_000), "1".to_owned()),
        expected
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0067")]
fn every_pair_of_five_bit_values() {
    for a in 0..32 {
        for b in 0..32 {
            assert_eq!(
                Solution::add_binary(format!("{a:b}"), format!("{b:b}")),
                format!("{:b}", a + b)
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0067")]
fn maximum_length_with_carries_and_alternating_bits() {
    let a = "10".repeat(5000);
    let b = "1".to_owned() + &"01".repeat(4999);
    assert_eq!(Solution::add_binary(a.clone(), b), "1".repeat(10_000));
    assert_eq!(Solution::add_binary(a.clone(), "0".into()), a);
    let ones = "1".repeat(10_000);
    assert_eq!(
        Solution::add_binary(ones.clone(), ones.clone()),
        format!("{ones}0")
    );
    assert_eq!(
        Solution::add_binary("1".into(), ones),
        format!("1{}", "0".repeat(10_000))
    );
}
