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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0252")]
fn containment_shared_boundaries_and_last_conflicts() {
    for (intervals, want) in [
        ([[3, 9], [0, 2], [3, 4]], false),
        ([[5, 8], [6, 8], [0, 1]], false),
        ([[0, 9], [1, 2], [9, 10]], false),
        ([[1, 4], [4, 9], [0, 1]], true),
        ([[0, 3], [8, 20], [19, 30]], false),
    ] {
        assert_eq!(
            Solution::can_attend_meetings(intervals.map(Vec::from).to_vec()),
            want
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0252")]
fn every_subset_of_short_meetings_matches_pairwise_overlap() {
    let slots = [[2, 4], [0, 1], [1, 2], [1, 3], [3, 4], [0, 4]];
    for mask in 1..64 {
        let meetings: Vec<_> = slots
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, x)| x.to_vec())
            .collect();
        let want = meetings
            .iter()
            .enumerate()
            .all(|(i, x)| meetings[..i].iter().all(|y| x[1] <= y[0] || y[1] <= x[0]));
        assert_eq!(
            Solution::can_attend_meetings(meetings.clone()),
            want,
            "{meetings:?}"
        );
    }
}
