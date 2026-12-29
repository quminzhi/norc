struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0397")]
fn base_and_powers() {
    assert_eq!(Solution::integer_replacement(1), 0);
    assert_eq!(Solution::integer_replacement(2), 1);
    assert_eq!(Solution::integer_replacement(8), 3);
    assert_eq!(Solution::integer_replacement(1024), 10);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0397")]
fn choose_the_odd_step() {
    assert_eq!(Solution::integer_replacement(3), 2);
    assert_eq!(Solution::integer_replacement(7), 4);
    assert_eq!(Solution::integer_replacement(15), 5);
    assert_eq!(Solution::integer_replacement(2147483647), 32);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0397")]
fn neighbors_of_powers_of_two() {
    for exponent in 3..=30 {
        let power = 1 << exponent;
        assert_eq!(Solution::integer_replacement(power), exponent);
        assert_eq!(Solution::integer_replacement(power - 1), exponent + 1);
        assert_eq!(Solution::integer_replacement(power + 1), exponent + 1);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0397")]
fn short_inputs_try_both_possible_odd_steps() {
    let mut costs = [0; 1025];
    for n in 2..costs.len() {
        // An odd adjustment is always followed by halving.
        costs[n] = if n % 2 == 0 {
            1 + costs[n / 2]
        } else {
            2 + costs[n / 2].min(costs[n / 2 + 1])
        };
        assert_eq!(Solution::integer_replacement(n as i32), costs[n], "n={n}");
    }
}
