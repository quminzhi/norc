#[track_caller]
fn check(rows: Vec<Vec<i32>>, expected: &[i32]) {
    let mut it = Vector2D::new(rows);
    for &x in expected {
        assert!(it.has_next());
        assert!(it.has_next());
        assert_eq!(it.next(), x);
    }
    assert!(!it.has_next());
    assert!(!it.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0251")]
fn empty_rows() {
    check(vec![], &[]);
    check(vec![vec![], vec![], vec![]], &[]);
    check(vec![vec![], vec![3], vec![]], &[3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0251")]
fn mixed_rows() {
    check(vec![vec![1, 2], vec![3], vec![4]], &[1, 2, 3, 4]);
    check(vec![vec![-1], vec![], vec![-1, 0], vec![]], &[-1, -1, 0]);
    let mut it = Vector2D::new(vec![vec![8], vec![], vec![5]]);
    assert_eq!(it.next(), 8);
    assert_eq!(it.next(), 5);
    assert!(!it.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0251")]
fn next_works_without_a_has_next_call_across_multiple_empty_rows() {
    for empties in [1, 2, 7, 50] {
        let mut rows = vec![vec![]; empties];
        rows.push(vec![2, -1, 0]);
        rows.extend(vec![vec![]; empties]);
        rows.push(vec![2, 2]);
        rows.push(vec![]);
        let mut it = Vector2D::new(rows);
        for expected in [2, -1, 0, 2, 2] {
            assert_eq!(it.next(), expected);
        }
        assert!(!it.has_next());
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0251")]
fn repeated_has_next_calls_do_not_skip_rows() {
    for rows in [
        vec![vec![0, 0], vec![], vec![], vec![3, 4], vec![]],
        vec![vec![], vec![-99, 99, -99], vec![], vec![99]],
        vec![vec![5], vec![], vec![6], vec![], vec![7], vec![8]],
    ] {
        let expected: Vec<_> = rows.iter().flatten().copied().collect();
        check(rows, &expected);
    }
}
