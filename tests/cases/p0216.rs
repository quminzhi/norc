struct Solution;

#[track_caller]
fn check(k: i32, n: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combination_sum3(k, n);
    for row in actual.iter_mut().chain(expected.iter_mut()) {
        row.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0216")]
fn valid_totals() {
    check(3, 7, vec![vec![1, 2, 4]]);
    check(3, 9, vec![vec![1, 2, 6], vec![1, 3, 5], vec![2, 3, 4]]);
    check(2, 17, vec![vec![8, 9]]);
    check(9, 45, vec![vec![1, 2, 3, 4, 5, 6, 7, 8, 9]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0216")]
fn not_enough_digits() {
    check(4, 1, vec![]);
    check(2, 2, vec![]);
    check(9, 46, vec![]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0216")]
fn tight_lower_and_upper_bounds() {
    check(4, 9, vec![]);
    check(4, 10, vec![vec![1, 2, 3, 4]]);
    check(4, 30, vec![vec![6, 7, 8, 9]]);
    check(4, 31, vec![]);
    check(8, 40, vec![vec![1, 2, 3, 4, 6, 7, 8, 9]]);
    check(9, 60, vec![]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0216")]
fn every_target_matches_the_number_of_distinct_digit_sets() {
    // Count sets by size and sum independently of the returned combinations.
    let mut ways = [[0usize; 61]; 10];
    ways[0][0] = 1;
    for digit in 1..=9 {
        for size in (1..=digit).rev() {
            for sum in digit..=60 {
                ways[size][sum] += ways[size - 1][sum - digit];
            }
        }
    }
    for (k, totals) in ways.into_iter().enumerate().skip(2) {
        for (sum, expected) in totals.into_iter().enumerate().skip(1) {
            let sets = Solution::combination_sum3(k as i32, sum as i32);
            assert_eq!(sets.len(), expected, "k={k}, sum={sum}");
            let mut seen = std::collections::HashSet::new();
            for mut digits in sets {
                assert_eq!(digits.len(), k);
                assert_eq!(digits.iter().sum::<i32>(), sum as i32);
                digits.sort_unstable();
                assert!(digits.iter().all(|d| (1..=9).contains(d)));
                assert!(digits.windows(2).all(|p| p[0] != p[1]));
                assert!(seen.insert(digits), "duplicate for k={k}, sum={sum}");
            }
        }
    }
}
