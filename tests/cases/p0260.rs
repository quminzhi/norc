struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, mut expected: Vec<i32>) {
    let mut actual = Solution::single_number(nums);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0260")]
fn mixed_values() {
    check(vec![1, 2, 1, 3, 2, 5], vec![3, 5]);
    check(vec![-1, 0], vec![-1, 0]);
    check(vec![0, 1, 0, 2], vec![1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0260")]
fn high_bit_and_negative_values() {
    check(vec![i32::MIN, 0, 5, 5], vec![i32::MIN, 0]);
    check(vec![i32::MAX, i32::MIN, -1, -1], vec![i32::MAX, i32::MIN]);
    check(vec![-3, -3, -2, -1], vec![-2, -1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0260")]
fn each_bit_can_be_the_only_distinguishing_bit() {
    for shift in 0..32 {
        let a = 42;
        let b = a ^ (1 << shift);
        check(vec![0, b, -7, 0, 99, a, -7, 99], vec![a, b]);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0260")]
fn order_and_pair_separation_do_not_matter() {
    let mut nums = [i32::MAX, 0, -13, -10, 12, 0, i32::MAX, 12];
    for _ in 0..nums.len() {
        check(nums.to_vec(), vec![-13, -10]);
        nums.rotate_left(1);
    }
}
