struct Solution;

fn check(rows: Vec<String>, expected: i32) {
    let matrix = rows.iter().map(|s| s.chars().collect()).collect();
    assert_eq!(Solution::maximal_square(matrix), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0221")]
fn area_not_side_length() {
    check(
        vec![
            "10100".to_owned(),
            "10111".to_owned(),
            "11111".to_owned(),
            "10010".to_owned(),
        ],
        4,
    );
    check(
        vec!["1111".to_owned(), "1111".to_owned(), "1111".to_owned()],
        9,
    );
    check(
        vec!["111".to_owned(), "101".to_owned(), "111".to_owned()],
        1,
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0221")]
fn thin_or_zero_matrix() {
    check(vec!["0".to_owned()], 0);
    check(vec!["00100".to_owned()], 1);
    check(vec!["1".to_owned(), "1".to_owned(), "1".to_owned()], 1);
    check(vec!["00".to_owned(), "00".to_owned()], 0);
}
