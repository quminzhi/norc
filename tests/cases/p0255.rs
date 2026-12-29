struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0255")]
fn valid_preorders() {
    assert!(Solution::verify_preorder(vec![5, 2, 1, 3, 6]));
    assert!(Solution::verify_preorder(vec![1, 2, 3, 4]));
    assert!(Solution::verify_preorder(vec![4, 3, 2, 1]));
    assert!(Solution::verify_preorder(vec![7]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0255")]
fn violated_ancestor_bounds() {
    assert!(!Solution::verify_preorder(vec![5, 2, 6, 1, 3]));
    assert!(!Solution::verify_preorder(vec![8, 5, 1, 7, 10, 6]));
    assert!(!Solution::verify_preorder(vec![3, 5, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0255")]
fn nested_bounds_with_unbalanced_subtrees() {
    for (order, want) in [
        (vec![8, 4, 2, 6, 5, 7, 10, 9, 11], true),
        (vec![8, 4, 6, 5, 7, 3, 9], false),
        (vec![1, 6, 2, 5, 3, 4], true),
        (vec![1, 6, 2, 5, 3, 7, 4], false),
        (vec![9, 8, 7, 10, 11, 5], false),
    ] {
        assert_eq!(Solution::verify_preorder(order), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0255")]
fn every_six_key_permutation_against_recursive_partitioning() {
    fn valid(seq: &[i32]) -> bool {
        let Some((&root, tail)) = seq.split_first() else {
            return true;
        };
        let split = tail.iter().position(|&x| x > root).unwrap_or(tail.len());
        let (left, right) = tail.split_at(split);
        right.iter().all(|&x| x > root) && valid(left) && valid(right)
    }
    fn visit(seq: &mut [i32], i: usize) {
        if i == seq.len() {
            assert_eq!(
                Solution::verify_preorder(seq.to_vec()),
                valid(seq),
                "{seq:?}"
            );
            return;
        }
        for j in i..seq.len() {
            seq.swap(i, j);
            visit(seq, i + 1);
            seq.swap(i, j);
        }
    }
    visit(&mut [1, 2, 3, 4, 5, 6], 0);
}
