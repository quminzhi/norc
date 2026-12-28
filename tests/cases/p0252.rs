struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0252")]
fn disjoint_or_touching() {
    assert!(Solution::can_attend_meetings(vec![]));
    assert!(Solution::can_attend_meetings(vec![vec![1, 2]]));
    assert!(Solution::can_attend_meetings(vec![vec![7, 10], vec![2, 4]]));
    assert!(Solution::can_attend_meetings(vec![
        vec![2, 3],
        vec![1, 2],
        vec![3, 4]
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0252")]
fn conflicts() {
    assert!(!Solution::can_attend_meetings(vec![
        vec![0, 30],
        vec![5, 10],
        vec![15, 20]
    ]));
    assert!(!Solution::can_attend_meetings(vec![vec![1, 3], vec![1, 3]]));
    assert!(!Solution::can_attend_meetings(vec![vec![6, 9], vec![1, 7]]));
}
