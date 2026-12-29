struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0365")]
fn attainable_and_exact_capacity() {
    assert!(Solution::can_measure_water(3, 5, 4));
    assert!(Solution::can_measure_water(1, 2, 3));
    assert!(Solution::can_measure_water(4, 6, 8));
    assert!(Solution::can_measure_water(6, 6, 6));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0365")]
fn common_factor_or_too_large() {
    assert!(!Solution::can_measure_water(2, 6, 5));
    assert!(!Solution::can_measure_water(3, 5, 9));
    assert!(!Solution::can_measure_water(5, 5, 1));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0365")]
fn jug_order_and_capacity_boundaries() {
    for (a, b, t, ok) in [
        (999, 1000, 1, true),
        (240, 360, 600, true),
        (240, 360, 720, false),
        (7, 14, 20, false),
        (1, 999, 1000, true),
        (1000, 1000, 999, false),
    ] {
        assert_eq!(Solution::can_measure_water(a, b, t), ok);
        assert_eq!(Solution::can_measure_water(b, a, t), ok);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0365")]
fn compare_small_jugs_to_reachable_fill_states() {
    for x in 1..=7 {
        for y in 1..=7 {
            let mut seen = std::collections::HashSet::new();
            let mut states = vec![(0, 0)];
            while let Some((a, b)) = states.pop() {
                if !seen.insert((a, b)) {
                    continue;
                }
                let right = a.min(y - b);
                let left = b.min(x - a);
                states.extend([
                    (x, b),
                    (a, y),
                    (0, b),
                    (a, 0),
                    (a - right, b + right),
                    (a + left, b - left),
                ]);
            }
            for t in 1..=x + y + 1 {
                let ok = seen.iter().any(|&(a, b)| a + b == t);
                assert_eq!(
                    Solution::can_measure_water(x, y, t),
                    ok,
                    "{x}, {y}, target {t}"
                );
            }
        }
    }
}
