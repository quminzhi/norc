// 373. Find K Pairs with Smallest Sums (Medium)
// https://leetcode.com/problems/find-k-pairs-with-smallest-sums/
//
// Both input arrays are nonempty and sorted in nondecreasing order. Choose k distinct index
// pairs (i,j) with the smallest sums nums1[i] + nums2[j]. Return their value pairs in any
// order. Repeated values preserve multiplicity. Any choice at a tie is valid. The product of
// the array lengths is at least k.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn k_smallest_pairs(nums1: Vec<i32>, nums2: Vec<i32>, k: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0373.rs");

struct Solution;

fn check(a: Vec<i32>, b: Vec<i32>, k: usize) {
    let mut frequencies = std::collections::HashMap::new();
    let mut sums = vec![];
    for &x in &a {
        for &y in &b {
            *frequencies.entry((x, y)).or_insert(0usize) += 1;
            sums.push(i64::from(x) + i64::from(y));
        }
    }
    sums.sort_unstable();
    sums.truncate(k);
    let result = Solution::k_smallest_pairs(a, b, k as i32);
    assert_eq!(result.len(), k);
    let mut actual = vec![];
    for pair in result {
        assert_eq!(pair.len(), 2);
        let (x, y) = (pair[0], pair[1]);
        let remaining = frequencies.get_mut(&(x, y)).expect("invalid value pair");
        assert!(*remaining > 0, "pair used too often");
        *remaining -= 1;
        actual.push(i64::from(x) + i64::from(y));
    }
    actual.sort_unstable();
    assert_eq!(actual, sums);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0373")]
fn different_row_lengths() {
    check(vec![1, 7, 11], vec![2, 4, 6], 3);
    check(vec![2], vec![3, 4, 5], 3);
    check(vec![-5, 0, 8], vec![-3], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0373")]
fn ties_multiplicity_and_extremes() {
    check(vec![1, 1, 2], vec![1, 2, 3], 4);
    check(vec![1, 2], vec![1, 2], 2);
    check(vec![0, 0], vec![0, 0], 4);
    check(
        vec![-1_000_000_000, 1_000_000_000],
        vec![-1_000_000_000, 1_000_000_000],
        2,
    );
}
