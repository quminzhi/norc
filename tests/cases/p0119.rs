struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0119")]
fn zero_based_index() {
    assert_eq!(Solution::get_row(0), vec![1]);
    assert_eq!(Solution::get_row(1), vec![1, 1]);
    assert_eq!(Solution::get_row(2), vec![1, 2, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0119")]
fn even_and_odd_indices() {
    assert_eq!(Solution::get_row(3), vec![1, 3, 3, 1]);
    assert_eq!(Solution::get_row(4), vec![1, 4, 6, 4, 1]);
    assert_eq!(Solution::get_row(7), vec![1, 7, 21, 35, 35, 21, 7, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0119")]
fn largest_row() {
    assert_eq!(
        Solution::get_row(33),
        vec![
            1, 33, 528, 5456, 40920, 237336, 1107568, 4272048, 13884156, 38567100, 92561040,
            193536720, 354817320, 573166440, 818809200, 1037158320, 1166803110, 1166803110,
            1037158320, 818809200, 573166440, 354817320, 193536720, 92561040, 38567100, 13884156,
            4272048, 1107568, 237336, 40920, 5456, 528, 33, 1
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0119")]
fn each_odd_or_even_row_is_symmetric_with_power_of_two_sum() {
    for n in 5..=32 {
        let row = Solution::get_row(n);
        assert_eq!(row.len(), n as usize + 1);
        assert!(row.iter().eq(row.iter().rev()));
        assert_eq!(row.into_iter().map(i64::from).sum::<i64>(), 1_i64 << n);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0119")]
fn adjacent_rows_reconstruct_the_next_interiors() {
    for n in [6, 8, 15, 16, 20, 29, 30, 31, 32] {
        let prev = Solution::get_row(n - 1);
        let mut expected = vec![1];
        expected.extend(prev.windows(2).map(|pair| pair[0] + pair[1]));
        expected.push(1);
        assert_eq!(Solution::get_row(n), expected, "row={n}");
    }
}
