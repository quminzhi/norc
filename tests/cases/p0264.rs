struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0264")]
fn first_values() {
    assert_eq!(Solution::nth_ugly_number(1), 1);
    assert_eq!(Solution::nth_ugly_number(2), 2);
    assert_eq!(Solution::nth_ugly_number(6), 6);
    assert_eq!(Solution::nth_ugly_number(7), 8);
    assert_eq!(Solution::nth_ugly_number(10), 12);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0264")]
fn duplicates_and_upper_bound() {
    assert_eq!(Solution::nth_ugly_number(11), 15);
    assert_eq!(Solution::nth_ugly_number(15), 24);
    assert_eq!(Solution::nth_ugly_number(100), 1536);
    assert_eq!(Solution::nth_ugly_number(1690), 2123366400);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0264")]
fn repeated_factor_collisions_do_not_consume_a_rank() {
    for (i, want) in [
        16, 18, 20, 24, 25, 27, 30, 32, 36, 40, 45, 48, 50, 54, 60, 64,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(Solution::nth_ugly_number(i as i32 + 12), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0264")]
fn selected_ranks_match_enumeration_of_prime_exponents() {
    let max = i64::from(i32::MAX);
    let mut values = Vec::new();
    let mut power2 = 1;
    while power2 <= max {
        let mut product = power2;
        while product <= max {
            let mut n = product;
            while n <= max {
                values.push(n);
                n *= 5;
            }
            product *= 3;
        }
        power2 *= 2;
    }
    values.sort_unstable();
    for rank in [48, 72, 200, 499, 1000, 1500, 1688, 1689] {
        assert_eq!(
            i64::from(Solution::nth_ugly_number(rank)),
            values[rank as usize - 1],
            "rank {rank}"
        );
    }
}
