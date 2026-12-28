struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0198")]
fn not_always_every_other_house() {
    assert_eq!(Solution::rob(vec![1, 2, 3, 1]), 4);
    assert_eq!(Solution::rob(vec![2, 7, 9, 3, 1]), 12);
    assert_eq!(Solution::rob(vec![2, 1, 1, 2]), 4);
    assert_eq!(Solution::rob(vec![4, 7, 4]), 8);
    assert_eq!(Solution::rob(vec![5, 1, 1, 5, 1, 1, 5]), 15);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0198")]
fn small_and_maximum_streets() {
    assert_eq!(Solution::rob(vec![0]), 0);
    assert_eq!(Solution::rob(vec![100]), 100);
    assert_eq!(Solution::rob(vec![9, 1]), 9);
    assert_eq!(Solution::rob(vec![0; 100]), 0);
    assert_eq!(Solution::rob(vec![400; 100]), 20_000);
}
