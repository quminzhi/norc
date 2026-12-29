struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn small_trees() {
    assert_eq!(Solution::num_trees(1), 1);
    assert_eq!(Solution::num_trees(2), 2);
    assert_eq!(Solution::num_trees(3), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn larger_trees() {
    assert_eq!(Solution::num_trees(4), 14);
    assert_eq!(Solution::num_trees(5), 42);
    assert_eq!(Solution::num_trees(10), 16796);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn largest_supported_input() {
    assert_eq!(Solution::num_trees(19), 1_767_263_190);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn distinct_root_choices_for_medium_trees() {
    for (n, expected) in [(6, 132), (7, 429), (8, 1430), (9, 4862), (11, 58_786)] {
        assert_eq!(Solution::num_trees(n), expected, "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn large_trees_agree_with_the_catalan_closed_form() {
    // Multiplying before dividing in i32 would overflow for these inputs.
    for n in 12_i64..=18 {
        let middle = (1..=n).fold(1_i64, |c, i| c * (n + i) / i);
        assert_eq!(
            i64::from(Solution::num_trees(n as i32)),
            middle / (n + 1),
            "n={n}"
        );
    }
}
