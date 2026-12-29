struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0136")]
fn interleaved_repetitions() {
    assert_eq!(Solution::single_number(vec![2, 2, 1]), 1);
    assert_eq!(Solution::single_number(vec![4, 1, 2, 1, 2]), 4);
    assert_eq!(Solution::single_number(vec![3, -1, 0, 3, -1, 0, 2]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0136")]
fn zero_and_signs() {
    assert_eq!(Solution::single_number(vec![-7, 0, -7, 0, -5]), -5);
    assert_eq!(Solution::single_number(vec![-1, -1, 0]), 0);
    assert_eq!(Solution::single_number(vec![0, 0, -1]), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0136")]
fn single_and_extreme_values() {
    assert_eq!(Solution::single_number(vec![8]), 8);
    assert_eq!(Solution::single_number(vec![30000, 30000, -30000]), -30000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0136")]
fn unmatched_value_at_each_position() {
    for unique in [-30_000, -2, 0, 30_000] {
        for index in 0..=6 {
            let mut values = vec![7, -7, 11, 7, 11, -7];
            values.insert(index, unique);
            assert_eq!(Solution::single_number(values), unique, "index {index}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0136")]
fn nearly_maximal_length_with_distant_pairs() {
    let mut values: Vec<_> = (1..=14_999).collect();
    values.push(-30_000);
    values.extend(1..=14_999);
    assert_eq!(Solution::single_number(values), -30_000);
}
