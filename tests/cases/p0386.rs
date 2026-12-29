struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0386")]
fn single_digit() {
    assert_eq!(Solution::lexical_order(1), vec![1]);
    assert_eq!(Solution::lexical_order(9), vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0386")]
fn decimal_boundaries() {
    assert_eq!(
        Solution::lexical_order(10),
        vec![1, 10, 2, 3, 4, 5, 6, 7, 8, 9]
    );
    assert_eq!(
        Solution::lexical_order(13),
        vec![1, 10, 11, 12, 13, 2, 3, 4, 5, 6, 7, 8, 9]
    );
    assert_eq!(
        Solution::lexical_order(22),
        vec![1, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 2, 20, 21, 22, 3, 4, 5, 6, 7, 8, 9]
    );
    assert_eq!(
        Solution::lexical_order(101),
        vec![
            1, 10, 100, 101, 11, 12, 13, 14, 15, 16, 17, 18, 19, 2, 20, 21, 22, 23, 24, 25, 26, 27,
            28, 29, 3, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 4, 40, 41, 42, 43, 44, 45, 46, 47,
            48, 49, 5, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 6, 60, 61, 62, 63, 64, 65, 66, 67,
            68, 69, 7, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 8, 80, 81, 82, 83, 84, 85, 86, 87,
            88, 89, 9, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0386")]
fn compare_against_decimal_string_order() {
    for n in [
        11, 19, 20, 89, 99, 100, 109, 119, 199, 998, 999, 1000, 1001, 1999,
    ] {
        let mut expected: Vec<i32> = (1..=n).collect();
        expected.sort_by_cached_key(i32::to_string);
        assert_eq!(Solution::lexical_order(n), expected, "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0386")]
fn largest_interval_is_complete_and_strictly_ordered() {
    let values = Solution::lexical_order(50_000);
    assert_eq!(values.len(), 50_000);
    let mut seen = vec![false; 50_001];
    for &x in &values {
        assert!(
            (1..=50_000).contains(&x) && !seen[x as usize],
            "invalid or repeated value {x}"
        );
        seen[x as usize] = true;
    }
    for pair in values.windows(2) {
        assert!(
            pair[0].to_string() < pair[1].to_string(),
            "out of order {pair:?}"
        );
    }
}
