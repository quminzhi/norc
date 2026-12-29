struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0118")]
fn first_two_rows() {
    assert_eq!(Solution::generate(1), vec![vec![1]]);
    assert_eq!(Solution::generate(2), vec![vec![1], vec![1, 1]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0118")]
fn small_triangles() {
    assert_eq!(
        Solution::generate(3),
        vec![vec![1], vec![1, 1], vec![1, 2, 1]]
    );
    assert_eq!(
        Solution::generate(5),
        vec![
            vec![1],
            vec![1, 1],
            vec![1, 2, 1],
            vec![1, 3, 3, 1],
            vec![1, 4, 6, 4, 1]
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0118")]
fn largest_triangle() {
    let rows = Solution::generate(30);
    assert_eq!(rows.len(), 30);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), i + 1);
        assert_eq!(row[0], 1);
        assert_eq!(row[i], 1);
        for j in 1..i {
            assert_eq!(row[j], rows[i - 1][j - 1] + rows[i - 1][j]);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0118")]
fn all_intermediate_row_counts_give_the_correct_shape_and_sums() {
    for count in 4..=29 {
        let rows = Solution::generate(count);
        assert_eq!(rows.len(), count as usize);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.len(), i + 1);
            assert!(row.iter().eq(row.iter().rev()));
            assert_eq!(row.iter().sum::<i32>(), 1 << i);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0118")]
fn last_row_matches_binomial_coefficients() {
    for n in [5, 8, 9, 11, 14, 20, 27, 28] {
        let row = Solution::generate(n + 1).pop().unwrap();
        let mut choose = 1_i64;
        for k in 0..=n {
            assert_eq!(i64::from(row[k as usize]), choose, "row={n}, k={k}");
            choose = choose * i64::from(n - k) / i64::from(k + 1);
        }
    }
}
