struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0179")]
fn different_widths() {
    assert_eq!(Solution::largest_number(vec![10, 2]), "210");
    assert_eq!(Solution::largest_number(vec![3, 30, 34, 5, 9]), "9534330");
    assert_eq!(
        Solution::largest_number(vec![0, 12, 1000000000]),
        "1210000000000"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0179")]
fn shared_prefixes_and_repeats() {
    assert_eq!(Solution::largest_number(vec![121, 12]), "12121");
    assert_eq!(Solution::largest_number(vec![8308, 830]), "8308830");
    assert_eq!(Solution::largest_number(vec![12, 1212, 12]), "12121212");
    assert_eq!(Solution::largest_number(vec![9; 100]), "9".repeat(100));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0179")]
fn canonical_zero() {
    assert_eq!(Solution::largest_number(vec![0]), "0");
    assert_eq!(Solution::largest_number(vec![0, 0, 0]), "0");
    assert_eq!(Solution::largest_number(vec![0, 0, 1]), "100");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0179")]
fn compare_all_six_orders_of_small_triples() {
    for a in [0, 1, 9, 10, 12, 121] {
        for b in [0, 3, 12, 30, 1212] {
            for c in [0, 11, 101, 121, 123] {
                let best = [
                    [a, b, c],
                    [a, c, b],
                    [b, a, c],
                    [b, c, a],
                    [c, a, b],
                    [c, b, a],
                ]
                .map(|[a, b, c]| format!("{a}{b}{c}"))
                .into_iter()
                .max()
                .unwrap();
                let expected = if best == "000" { "0" } else { &best };
                assert_eq!(
                    Solution::largest_number(vec![a, b, c]),
                    expected,
                    "{a}, {b}, {c}"
                );
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0179")]
fn long_numeric_strings_and_many_zeros() {
    let mut nums = vec![0; 100];
    assert_eq!(Solution::largest_number(nums.clone()), "0");
    nums[50] = 100;
    assert_eq!(
        Solution::largest_number(nums),
        format!("1{}", "0".repeat(101))
    );
    assert_eq!(
        Solution::largest_number(vec![1_000_000_000; 100]),
        "1000000000".repeat(100)
    );
}
