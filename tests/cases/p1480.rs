struct Solution;

#[test]
fn example() {
    assert_eq!(Solution::running_sum(vec![1, 2, 3, 4]), vec![1, 3, 6, 10]);
}

#[test]
fn single_element() {
    assert_eq!(Solution::running_sum(vec![-3]), vec![-3]);
}
