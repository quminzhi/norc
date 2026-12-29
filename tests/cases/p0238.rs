struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0238")]
fn ordinary_products() {
    assert_eq!(
        Solution::product_except_self(vec![1, 2, 3, 4]),
        vec![24, 12, 8, 6]
    );
    assert_eq!(
        Solution::product_except_self(vec![-1, 2, -3]),
        vec![-6, 3, -2]
    );
    assert_eq!(Solution::product_except_self(vec![2, 2]), vec![2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0238")]
fn zero_factors() {
    assert_eq!(
        Solution::product_except_self(vec![-1, 1, 0, -3, 3]),
        vec![0, 0, 9, 0, 0]
    );
    assert_eq!(Solution::product_except_self(vec![0, 5]), vec![5, 0]);
    assert_eq!(
        Solution::product_except_self(vec![1, 0, 0, 3]),
        vec![0, 0, 0, 0]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0238")]
fn exactly_one_zero_at_every_possible_position() {
    for i in 0..5 {
        let mut nums = vec![-2, 3, -4, -5];
        nums.insert(i, 0);
        let mut expected = vec![0; 5];
        expected[i] = -120;
        assert_eq!(Solution::product_except_self(nums), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0238")]
fn compare_against_skipping_each_index() {
    for mut code in 0..625 {
        let nums: Vec<i32> = (0..4)
            .map(|_| {
                let n = code % 5 - 2;
                code /= 5;
                n
            })
            .collect();
        let expected: Vec<i32> = (0..4)
            .map(|i| {
                nums.iter()
                    .enumerate()
                    .filter(|(j, _)| i != *j)
                    .map(|(_, x)| x)
                    .product()
            })
            .collect();
        assert_eq!(
            Solution::product_except_self(nums.clone()),
            expected,
            "{nums:?}"
        );
    }
}
