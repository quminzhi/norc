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
