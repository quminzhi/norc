struct Solution;

#[test]
fn example() {
    assert_eq!(Solution::running_sum(vec![1, 2, 3, 4]), vec![1, 3, 6, 10]);
}

#[test]
fn single_element() {
    assert_eq!(Solution::running_sum(vec![-3]), vec![-3]);
}

#[test]
fn zeroes_and_sign_changes() {
    for (input, expected) in [
        (vec![0], vec![0]),
        (vec![0, 0, 0], vec![0, 0, 0]),
        (vec![-1, -2, -3], vec![-1, -3, -6]),
        (vec![5, -5, 0, 4, -10], vec![5, 0, 0, 4, -6]),
        (vec![1_000_000, -1_000_000, 1], vec![1_000_000, 0, 1]),
    ] {
        assert_eq!(Solution::running_sum(input), expected);
    }
}

#[test]
fn consecutive_differences_recover_the_input() {
    for n in [2, 3, 7, 32, 1000] {
        let nums: Vec<_> = (0..n).map(|i| i % 11 - 5).collect();
        let result = Solution::running_sum(nums.clone());
        assert_eq!(result.len(), nums.len());
        assert_eq!(result[0], nums[0]);
        for i in 1..nums.len() {
            assert_eq!(result[i] - result[i - 1], nums[i], "index {i}");
        }
    }
}
