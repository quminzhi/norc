struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0202")]
fn reach_one() {
    assert!(Solution::is_happy(1));
    assert!(Solution::is_happy(19));
    assert!(Solution::is_happy(7));
    assert!(Solution::is_happy(1000000000));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0202")]
fn cycles() {
    assert!(!Solution::is_happy(2));
    assert!(!Solution::is_happy(4));
    assert!(!Solution::is_happy(20));
    assert!(!Solution::is_happy(i32::MAX));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0202")]
fn all_positive_numbers_below_one_hundred() {
    let happy = [
        1, 7, 10, 13, 19, 23, 28, 31, 32, 44, 49, 68, 70, 79, 82, 86, 91, 94, 97,
    ];
    for n in 1..100 {
        assert_eq!(Solution::is_happy(n), happy.contains(&n), "n = {n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0202")]
fn digit_permutations_and_leading_powers_of_ten() {
    for n in [19, 91, 109, 901, 190, 910] {
        assert!(Solution::is_happy(n * 1_000_000));
    }
    for n in [4, 16, 37, 58, 89, 145, 42, 20] {
        assert!(!Solution::is_happy(n * 10_000_000));
    }
}
