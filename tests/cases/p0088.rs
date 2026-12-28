struct Solution;

fn check(left: &[i32], right: &[i32], expected: &[i32]) {
    let mut nums1 = left.to_vec();
    nums1.resize(left.len() + right.len(), 0);
    let mut nums2 = right.to_vec();
    Solution::merge(
        &mut nums1,
        left.len() as i32,
        &mut nums2,
        right.len() as i32,
    );
    assert_eq!(nums1, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0088")]
fn interleaved_values() {
    check(&[1, 2, 3], &[2, 5, 6], &[1, 2, 2, 3, 5, 6]);
    check(&[-2, 0, 0], &[-2, -1, 0], &[-2, -2, -1, 0, 0, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0088")]
fn one_empty_range() {
    check(&[], &[1], &[1]);
    check(&[-1, 0], &[], &[-1, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0088")]
fn disjoint_ranges() {
    check(&[5, 7], &[1, 2, 3], &[1, 2, 3, 5, 7]);
    check(&[1, 2], &[3, 4], &[1, 2, 3, 4]);
}
