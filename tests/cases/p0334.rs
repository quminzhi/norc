struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0334")]
fn nonadjacent_and_extreme() {
    assert!(Solution::increasing_triplet(vec![1, 2, 3]));
    assert!(Solution::increasing_triplet(vec![2, 1, 5, 0, 4, 6]));
    assert!(Solution::increasing_triplet(vec![1, 3, 0, 4]));
    assert!(Solution::increasing_triplet(vec![i32::MIN, 0, i32::MAX]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0334")]
fn strict_inequalities() {
    assert!(!Solution::increasing_triplet(vec![1, 2]));
    assert!(!Solution::increasing_triplet(vec![5, 4, 3, 2, 1]));
    assert!(!Solution::increasing_triplet(vec![1, 1, 2, 2]));
    assert!(!Solution::increasing_triplet(vec![1, 1, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0334")]
fn old_pair_survives_a_late_minimum() {
    for (nums, want) in [
        (vec![42], false),
        (vec![5, 7, 1, 2, 0, 3], true),
        (vec![4, 7, 2, 1, 8], true),
        (vec![10, 8, 7, 3, 4, 0, 4], false),
        (vec![1, 2, 1, 2, 1, 2], false),
        (vec![i32::MIN, i32::MAX, i32::MAX], false),
        (vec![i32::MIN, i32::MIN + 1, i32::MIN + 2], true),
        (vec![i32::MAX - 2, i32::MAX - 1, i32::MAX], true),
    ] {
        assert_eq!(Solution::increasing_triplet(nums), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0334")]
fn compare_all_index_triples_on_short_inputs() {
    for mut code in 0..4_i32.pow(5) {
        let mut a = [0; 5];
        for value in &mut a {
            *value = code % 4 - 2;
            code /= 4;
        }
        let expected =
            (0..3).any(|i| (i + 1..4).any(|j| (j + 1..5).any(|k| a[i] < a[j] && a[j] < a[k])));
        assert_eq!(Solution::increasing_triplet(a.to_vec()), expected, "{a:?}");
    }
}
