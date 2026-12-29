struct Solution;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0088")]
fn merging_across_equal_values_and_zero_padding() {
    let parts: &[&[i32]] = &[
        &[],
        &[0],
        &[-1, -1],
        &[-9, -3, 0, 0],
        &[0, 0, 1, 1, 1],
        &[-1_000_000_000, 1_000_000_000],
    ];
    for &left in parts {
        for &right in parts {
            if left.is_empty() && right.is_empty() {
                continue;
            }
            let mut expected = [left, right].concat();
            expected.sort_unstable();
            check(left, right, &expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0088")]
fn full_capacity_interleaving_and_long_remainders() {
    let evens: Vec<_> = (0..200).step_by(2).collect();
    let odds: Vec<_> = (1..200).step_by(2).collect();
    let expected: Vec<_> = (0..200).collect();
    check(&evens, &odds, &expected);
    check(&odds, &evens, &expected);
    check(&expected[..1], &expected[1..], &expected);
    check(&expected[1..], &expected[..1], &expected);
}
