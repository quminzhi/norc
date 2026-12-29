struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0122")]
fn separate_trades() {
    assert_eq!(Solution::max_profit(vec![7, 1, 5, 3, 6, 4]), 7);
    assert_eq!(Solution::max_profit(vec![1, 4, 2, 6]), 7);
    assert_eq!(Solution::max_profit(vec![0, 10000, 0, 10000]), 20000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0122")]
fn no_trade_needed() {
    assert_eq!(Solution::max_profit(vec![9]), 0);
    assert_eq!(Solution::max_profit(vec![7, 6, 4, 3, 1]), 0);
    assert_eq!(Solution::max_profit(vec![2, 2, 2]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0122")]
fn hold_through_a_rise() {
    assert_eq!(Solution::max_profit(vec![1, 2, 3, 4, 5]), 4);
    assert_eq!(Solution::max_profit(vec![1, 1, 2, 2, 3, 3]), 2);
    assert_eq!(Solution::max_profit(vec![5, 1, 5, 5, 1]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0122")]
fn all_short_price_histories_match_legal_trading_schedules() {
    fn best(prices: &[i32], holding: bool) -> i32 {
        let Some((&price, future)) = prices.split_first() else {
            return 0;
        };
        let wait = best(future, holding);
        let trade = if holding { price } else { -price };
        wait.max(trade + best(future, !holding))
    }
    for mut pattern in 0..3_usize.pow(6) {
        let prices: Vec<_> = (0..6)
            .map(|_| {
                let price = [0, 7, 10_000][pattern % 3];
                pattern /= 3;
                price
            })
            .collect();
        assert_eq!(
            Solution::max_profit(prices.clone()),
            best(&prices, false),
            "{prices:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0122")]
fn maximum_length_histories_do_not_limit_trade_count() {
    assert_eq!(
        Solution::max_profit([0, 10_000].repeat(15_000)),
        150_000_000
    );
    assert_eq!(
        Solution::max_profit([10_000, 0].repeat(15_000)),
        149_990_000
    );
    assert_eq!(
        Solution::max_profit([1, 1, 7, 7, 3, 3].repeat(5000)),
        30_000
    );
}
