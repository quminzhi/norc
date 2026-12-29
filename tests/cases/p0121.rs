struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0121")]
fn sell_only_after_buying() {
    assert_eq!(Solution::max_profit(vec![7, 1, 5, 3, 6, 4]), 5);
    assert_eq!(Solution::max_profit(vec![8, 2, 7, 1, 4]), 5);
    assert_eq!(Solution::max_profit(vec![3, 5, 1, 9]), 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0121")]
fn no_gain() {
    assert_eq!(Solution::max_profit(vec![5]), 0);
    assert_eq!(Solution::max_profit(vec![7, 6, 4, 3, 1]), 0);
    assert_eq!(Solution::max_profit(vec![4, 4, 4]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0121")]
fn boundaries_and_ties() {
    assert_eq!(Solution::max_profit(vec![0, 10000]), 10000);
    assert_eq!(Solution::max_profit(vec![2, 2, 3, 3, 7]), 5);
    assert_eq!(Solution::max_profit(vec![1, 4, 2, 6]), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0121")]
fn all_short_price_histories_match_one_buy_and_sell() {
    for mut pattern in 0..3_usize.pow(6) {
        let prices: Vec<_> = (0..6)
            .map(|_| {
                let price = [0, 3, 10_000][pattern % 3];
                pattern /= 3;
                price
            })
            .collect();
        let mut best = 0;
        for (i, &buy) in prices.iter().enumerate() {
            for &sell in &prices[i + 1..] {
                best = best.max(sell - buy);
            }
        }
        assert_eq!(Solution::max_profit(prices.clone()), best, "{prices:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0121")]
fn maximum_length_plateaus_with_the_larger_gain_late() {
    let mut prices = vec![5_000; 100_000];
    prices[0] = 10_000;
    prices[1] = 0;
    prices[99_999] = 9_999;
    assert_eq!(Solution::max_profit(prices), 9_999);
    assert_eq!(Solution::max_profit([0, 10_000].repeat(50_000)), 10_000);
}
