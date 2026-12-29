struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0011")]
fn width_and_limiting_height() {
    assert_eq!(Solution::max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
    assert_eq!(Solution::max_area(vec![1, 2, 4, 3]), 4);
    assert_eq!(Solution::max_area(vec![1, 9, 9, 1]), 9);
    assert_eq!(Solution::max_area(vec![5, 1, 1, 5]), 15);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0011")]
fn short_or_flat() {
    assert_eq!(Solution::max_area(vec![1, 1]), 1);
    assert_eq!(Solution::max_area(vec![0, 9]), 0);
    assert_eq!(Solution::max_area(vec![0, 0, 0]), 0);
    assert_eq!(Solution::max_area(vec![7, 7, 7, 7]), 21);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0011")]
fn exhaust_short_profiles_against_all_pairs() {
    for mut code in 0..4_usize.pow(5) {
        let h: Vec<_> = (0..5)
            .map(|_| {
                let value = (code % 4) as i32;
                code /= 4;
                value
            })
            .collect();
        let mut best = 0;
        for i in 0..h.len() {
            for j in i + 1..h.len() {
                best = best.max((j - i) as i32 * h[i].min(h[j]));
            }
        }
        assert_eq!(Solution::max_area(h.clone()), best, "{h:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0011")]
fn full_width_and_internal_tall_pairs() {
    let mut h = vec![0; 100_000];
    h[0] = 10_000;
    h[99_999] = 10_000;
    assert_eq!(Solution::max_area(h), 999_990_000);
    assert_eq!(Solution::max_area(vec![0, 10_000, 0, 0, 10_000, 0]), 30_000);
    assert_eq!(Solution::max_area(vec![0, 10_000, 0, 0]), 0);
    assert_eq!(Solution::max_area(vec![1, 2, 3, 4, 5, 6]), 9);
}
