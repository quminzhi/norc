struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0253")]
fn room_reuse() {
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![0, 30], vec![5, 10], vec![15, 20]]),
        2
    );
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![7, 10], vec![2, 4]]),
        1
    );
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![2, 3], vec![1, 2], vec![3, 4]]),
        1
    );
    assert_eq!(Solution::min_meeting_rooms(vec![vec![1, 2]]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0253")]
fn simultaneous_meetings() {
    assert_eq!(Solution::min_meeting_rooms(vec![vec![1, 3], vec![1, 3]]), 2);
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![1, 6], vec![1, 5], vec![2, 4], vec![4, 6]]),
        3
    );
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![0, 3], vec![1, 2], vec![2, 4], vec![3, 5]]),
        2
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0253")]
fn simultaneous_arrivals_reuse_every_departing_room() {
    for n in 1..=8 {
        let mut meetings = vec![vec![2, 4]; n];
        meetings.extend(vec![vec![1, 2]; n]);
        meetings.push(vec![0, 5]);
        assert_eq!(Solution::min_meeting_rooms(meetings), n as i32 + 1);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0253")]
fn short_meeting_schedules_match_peak_occupancy() {
    let slots = [[1, 4], [0, 5], [2, 4], [4, 6], [1, 2], [3, 5], [0, 2]];
    for mask in 1..128 {
        let meetings: Vec<_> = slots
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, x)| x.to_vec())
            .collect();
        let peak = (0..6)
            .map(|t| meetings.iter().filter(|m| m[0] <= t && t < m[1]).count())
            .max()
            .unwrap();
        assert_eq!(
            Solution::min_meeting_rooms(meetings.clone()),
            peak as i32,
            "{meetings:?}"
        );
    }
}
