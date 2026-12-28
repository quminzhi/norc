struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0057")]
fn cross_one_or_many() {
    assert_eq!(
        Solution::insert(vec![vec![1, 3], vec![6, 9]], vec![2, 5]),
        vec![vec![1, 5], vec![6, 9]]
    );
    assert_eq!(
        Solution::insert(
            vec![
                vec![1, 2],
                vec![3, 5],
                vec![6, 7],
                vec![8, 10],
                vec![12, 16]
            ],
            vec![4, 8]
        ),
        vec![vec![1, 2], vec![3, 10], vec![12, 16]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0057")]
fn no_overlaps() {
    assert_eq!(Solution::insert(vec![], vec![3, 3]), vec![vec![3, 3]]);
    assert_eq!(
        Solution::insert(vec![vec![3, 4]], vec![0, 1]),
        vec![vec![0, 1], vec![3, 4]]
    );
    assert_eq!(
        Solution::insert(vec![vec![0, 1]], vec![3, 4]),
        vec![vec![0, 1], vec![3, 4]]
    );
    assert_eq!(
        Solution::insert(vec![vec![1, 3], vec![8, 9]], vec![5, 6]),
        vec![vec![1, 3], vec![5, 6], vec![8, 9]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0057")]
fn containment_and_touching() {
    assert_eq!(
        Solution::insert(vec![vec![1, 10]], vec![2, 5]),
        vec![vec![1, 10]]
    );
    assert_eq!(
        Solution::insert(vec![vec![1, 2], vec![4, 5]], vec![2, 4]),
        vec![vec![1, 5]]
    );
    assert_eq!(
        Solution::insert(vec![vec![2, 3], vec![4, 5]], vec![0, 7]),
        vec![vec![0, 7]]
    );
}
