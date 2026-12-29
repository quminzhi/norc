struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0309")]
fn cooldown_matters() {
    assert_eq!(Solution::max_profit(vec![1, 2, 3, 0, 2]), 3);
    assert_eq!(Solution::max_profit(vec![1, 2, 1, 2]), 1);
    assert_eq!(Solution::max_profit(vec![1, 4, 0, 1, 5]), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0309")]
fn flat_and_short_series() {
    assert_eq!(Solution::max_profit(vec![1]), 0);
    assert_eq!(Solution::max_profit(vec![2, 1]), 0);
    assert_eq!(Solution::max_profit(vec![1, 2]), 1);
    assert_eq!(Solution::max_profit(vec![3, 3, 3]), 0);
    assert_eq!(Solution::max_profit(vec![9, 7, 4, 1]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0309")]
fn skip_an_early_sale_or_wait_a_full_day() {
    for (prices, profit) in [
        (vec![0, 1, 0, 10], 10),
        (vec![0, 5, 0, 0, 6], 11),
        (vec![2, 4, 1, 7], 6),
        (vec![5, 5, 0, 0, 5, 5], 5),
        (vec![0, 10, 0, 5, 10, 0, 10], 20),
    ] {
        assert_eq!(Solution::max_profit(prices), profit);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0309")]
fn small_price_histories_match_enumerated_trades() {
    fn trades(prices: &[i32]) -> i32 {
        let mut best = 0;
        for buy in 0..prices.len() {
            for sell in buy + 1..prices.len() {
                let rest = prices.get(sell + 2..).unwrap_or_default();
                best = best.max(prices[sell] - prices[buy] + trades(rest));
            }
        }
        best
    }
    for mut code in 0..3_i32.pow(6) {
        let mut prices = [0; 6];
        for p in &mut prices {
            *p = code % 3;
            code /= 3;
        }
        assert_eq!(
            Solution::max_profit(prices.to_vec()),
            trades(&prices),
            "{prices:?}"
        );
    }
}
