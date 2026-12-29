struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0338")]
fn small_bounds() {
    assert_eq!(Solution::count_bits(0), vec![0]);
    assert_eq!(Solution::count_bits(1), vec![0, 1]);
    assert_eq!(Solution::count_bits(2), vec![0, 1, 1]);
    assert_eq!(Solution::count_bits(5), vec![0, 1, 1, 2, 1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0338")]
fn bit_boundaries() {
    assert_eq!(Solution::count_bits(8), vec![0, 1, 1, 2, 1, 2, 2, 3, 1]);
    assert_eq!(
        Solution::count_bits(10),
        vec![0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0338")]
fn boundaries_around_new_highest_bits() {
    for power in 4..=16 {
        let n = 1 << power;
        for end in n - 1..=n + 1 {
            let got = Solution::count_bits(end);
            assert_eq!(got.len(), end as usize + 1);
            assert_eq!(got[end as usize], end.count_ones() as i32);
            assert_eq!(got[n as usize - 1], power);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0338")]
fn entire_maximum_output_matches_bit_population() {
    let counts = Solution::count_bits(100_000);
    assert_eq!(counts.len(), 100_001);
    for (i, &count) in counts.iter().enumerate() {
        assert_eq!(count, i.count_ones() as i32, "i={i}");
    }
}
