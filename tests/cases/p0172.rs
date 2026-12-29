struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0172")]
fn small_factorials() {
    assert_eq!(Solution::trailing_zeroes(0), 0);
    assert_eq!(Solution::trailing_zeroes(1), 0);
    assert_eq!(Solution::trailing_zeroes(3), 0);
    assert_eq!(Solution::trailing_zeroes(5), 1);
    assert_eq!(Solution::trailing_zeroes(10), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0172")]
fn crossing_powers_of_five() {
    assert_eq!(Solution::trailing_zeroes(24), 4);
    assert_eq!(Solution::trailing_zeroes(25), 6);
    assert_eq!(Solution::trailing_zeroes(26), 6);
    assert_eq!(Solution::trailing_zeroes(124), 28);
    assert_eq!(Solution::trailing_zeroes(125), 31);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0172")]
fn larger_inputs() {
    assert_eq!(Solution::trailing_zeroes(100), 24);
    assert_eq!(Solution::trailing_zeroes(625), 156);
    assert_eq!(Solution::trailing_zeroes(10000), 2499);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0172")]
fn count_digits_in_exact_small_factorials() {
    let mut factorial = 1_u64;
    for n in 1..=20 {
        factorial *= n;
        let suffix = factorial
            .to_string()
            .chars()
            .rev()
            .take_while(|&c| c == '0')
            .count();
        assert_eq!(Solution::trailing_zeroes(n as i32), suffix as i32, "{n}!");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0172")]
fn count_factors_contributed_by_each_integer() {
    let mut count = 0;
    for n in 1..=10_000 {
        let mut factor = n;
        while factor % 5 == 0 {
            count += 1;
            factor /= 5;
        }
        if n % 97 == 0 || (3124..=3126).contains(&n) {
            assert_eq!(Solution::trailing_zeroes(n), count, "{n}!");
        }
    }
}
