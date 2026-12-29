struct Solution;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0221")]
fn largest_square_can_be_flush_with_an_edge() {
    for (rows, area) in [
        (["00111", "00111", "00111", "00001"], 9),
        (["00100", "11100", "11100", "11100"], 9),
        (["11111", "11111", "00000", "11111"], 4),
        (["10101", "01010", "10101", "01010"], 1),
        (["11111", "11011", "11111", "11111"], 4),
    ] {
        check(rows.into_iter().map(String::from).collect(), area);
    }
    check(vec!["1".repeat(300); 300], 90000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0221")]
fn all_three_by_three_matrices() {
    for bits in 0..512 {
        let cells: Vec<_> = (0..9)
            .map(|i| if bits & (1 << i) == 0 { '0' } else { '1' })
            .collect();
        let has_block = [0, 1, 3, 4].iter().any(|&corner| {
            [0, 1, 3, 4]
                .iter()
                .all(|&offset| cells[corner + offset] == '1')
        });
        let area = if bits == 511 {
            9
        } else if has_block {
            4
        } else if bits == 0 {
            0
        } else {
            1
        };
        check(
            cells.chunks(3).map(|row| row.iter().collect()).collect(),
            area,
        );
    }
}
