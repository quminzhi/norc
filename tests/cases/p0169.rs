struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn strict_majority() {
    assert_eq!(Solution::majority_element(vec![3, 2, 3]), 3);
    assert_eq!(Solution::majority_element(vec![2, 2, 1, 1, 1, 2, 2]), 2);
    assert_eq!(Solution::majority_element(vec![5, 2, 3, 5, 5, 5]), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn not_necessarily_the_first_value() {
    assert_eq!(Solution::majority_element(vec![1, 3, 3]), 3);
    assert_eq!(Solution::majority_element(vec![1, 2, 0, 0, 0]), 0);
    assert_eq!(
        Solution::majority_element(vec![1000000000, -1000000000, -1000000000]),
        -1000000000
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn unanimous() {
    assert_eq!(Solution::majority_element(vec![7]), 7);
    assert_eq!(Solution::majority_element(vec![-1, -1, -1]), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn every_binary_sequence_with_an_odd_length_of_nine() {
    for mask in 0_u32..512 {
        let v = (0..9)
            .map(|i| {
                if mask & (1 << i) == 0 {
                    -7
                } else {
                    1_000_000_000
                }
            })
            .collect();
        let expected = if mask.count_ones() > 4 {
            1_000_000_000
        } else {
            -7
        };
        assert_eq!(Solution::majority_element(v), expected, "mask {mask:09b}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn just_over_half_after_many_distinct_values() {
    let mut values: Vec<_> = (1..=24_999).collect();
    values.resize(50_000, -1_000_000_000);
    for shift in [0, 1, 128, 24_999] {
        values.rotate_left(shift);
        assert_eq!(Solution::majority_element(values.clone()), -1_000_000_000);
    }
}
