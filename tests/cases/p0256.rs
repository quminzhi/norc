struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0256")]
fn choose_across_rows() {
    assert_eq!(
        Solution::min_cost(vec![vec![17, 2, 17], vec![16, 16, 5], vec![14, 3, 19]]),
        10
    );
    assert_eq!(Solution::min_cost(vec![vec![7, 6, 2]]), 2);
    assert_eq!(
        Solution::min_cost(vec![vec![1, 10, 10], vec![1, 20, 20]]),
        11
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0256")]
fn ties_and_alternation() {
    assert_eq!(
        Solution::min_cost(vec![vec![2, 2, 2], vec![2, 2, 2], vec![2, 2, 2]]),
        6
    );
    assert_eq!(
        Solution::min_cost(vec![vec![3, 2, 4], vec![4, 2, 1], vec![9, 9, 1]]),
        6
    );
    assert_eq!(
        Solution::min_cost(vec![vec![1, 2, 3], vec![2, 1, 3], vec![1, 2, 3]]),
        3
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0256")]
fn globally_optimal_first_color_can_be_more_expensive() {
    for offset in 0..3 {
        let mut costs = [[1, 4, 8], [1, 17, 20], [2, 1, 16], [1, 3, 7]];
        for row in &mut costs {
            row.rotate_left(offset);
        }
        assert_eq!(Solution::min_cost(costs.map(Vec::from).to_vec()), 7);
    }
    assert_eq!(Solution::min_cost(vec![vec![1, 1, 20]; 100]), 100);
    assert_eq!(Solution::min_cost(vec![vec![20, 20, 20]; 100]), 2000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0256")]
fn compare_against_every_legal_color_sequence() {
    for seed in 0..27 {
        let costs: Vec<Vec<_>> = (0..5)
            .map(|row| {
                (0..3)
                    .map(|col| 1 + (seed * (col + 1) + row * row + col * row) % 19)
                    .collect()
            })
            .collect();
        let mut best = i32::MAX;
        for mut code in 0..243 {
            let mut last = None;
            let mut total = 0;
            for row in &costs {
                let color = code % 3;
                code /= 3;
                if Some(color) == last {
                    total = i32::MAX;
                    break;
                }
                total += row[color];
                last = Some(color);
            }
            best = best.min(total);
        }
        assert_eq!(Solution::min_cost(costs), best, "seed {seed}");
    }
}
