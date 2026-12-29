struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0356")]
fn integer_and_half_integer_axes() {
    assert!(Solution::is_reflected(vec![vec![1, 1], vec![-1, 1]]));
    assert!(Solution::is_reflected(vec![
        vec![1, 2],
        vec![4, 2],
        vec![2, 3],
        vec![3, 3]
    ]));
    assert!(Solution::is_reflected(vec![vec![0, 1], vec![0, 2]]));
    assert!(Solution::is_reflected(vec![
        vec![1, 0],
        vec![1, 0],
        vec![3, 0]
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0356")]
fn check_both_coordinates() {
    assert!(!Solution::is_reflected(vec![vec![1, 1], vec![-1, -1]]));
    assert!(!Solution::is_reflected(vec![
        vec![0, 1],
        vec![4, 1],
        vec![1, 1]
    ]));
    assert!(!Solution::is_reflected(vec![
        vec![1, 3],
        vec![2, 4],
        vec![4, 3]
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0356")]
fn negative_axes_and_points_on_the_reflection_line() {
    assert!(Solution::is_reflected(vec![vec![-6, 2]]));
    assert!(Solution::is_reflected(vec![
        vec![-5, 0],
        vec![-4, 3],
        vec![-1, 3],
        vec![0, 0]
    ]));
    assert!(Solution::is_reflected(vec![
        vec![-9, -1],
        vec![3, -1],
        vec![-3, 7],
        vec![-3, -1]
    ]));
    assert!(!Solution::is_reflected(vec![
        vec![-5, 2],
        vec![1, 2],
        vec![-3, 1]
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0356")]
fn rows_must_share_one_axis() {
    for shift in [-100, -1, 0, 13, 100] {
        let mut points = vec![
            vec![shift - 2, 0],
            vec![shift + 2, 0],
            vec![shift + 1, 1],
            vec![shift - 1, 1],
        ];
        assert!(Solution::is_reflected(points.clone()));
        points[2][0] += 1;
        assert!(!Solution::is_reflected(points));
    }
}
