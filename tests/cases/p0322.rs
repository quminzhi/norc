struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0322")]
fn reuse_and_non_greedy_choices() {
    assert_eq!(Solution::coin_change(vec![1, 2, 5], 11), 3);
    assert_eq!(Solution::coin_change(vec![1, 3, 4], 6), 2);
    assert_eq!(Solution::coin_change(vec![2, 4, 8], 16), 2);
    assert_eq!(Solution::coin_change(vec![5, 2], 3), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0322")]
fn zero_unreachable_and_large_coins() {
    assert_eq!(Solution::coin_change(vec![2], 0), 0);
    assert_eq!(Solution::coin_change(vec![2], 3), -1);
    assert_eq!(Solution::coin_change(vec![i32::MAX, 3], 12), 4);
    assert_eq!(Solution::coin_change(vec![1], 10000), 10000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0322")]
fn tricky_denominations_and_unreachable_remainders() {
    for (coins, amount, expected) in [
        (vec![186, 419, 83, 408], 6249, 20),
        (vec![4, 7], 9, -1),
        (vec![10, 6, 1], 12, 2),
        (vec![9, 8, 7], 24, 3),
        (vec![i32::MAX, 9999, 10000], 10000, 1),
        (vec![9998, 9999], 10000, -1),
    ] {
        assert_eq!(Solution::coin_change(coins, amount), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0322")]
fn all_small_targets_with_two_coins() {
    for a in 1..=6 {
        for b in a + 1..=9 {
            for amount in 0..=32 {
                let fewest = (0..=amount / a)
                    .filter_map(|x| {
                        let remainder = amount - x * a;
                        (remainder % b == 0).then_some(x + remainder / b)
                    })
                    .min()
                    .unwrap_or(-1);
                assert_eq!(
                    Solution::coin_change(vec![b, a], amount),
                    fewest,
                    "{a}, {b} for {amount}"
                );
            }
        }
    }
}
