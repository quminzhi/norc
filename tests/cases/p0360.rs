struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0360")]
fn parabolas() {
    assert_eq!(
        Solution::sort_transformed_array(vec![-4, -2, 2, 4], 1, 3, 5),
        vec![3, 9, 15, 33]
    );
    assert_eq!(
        Solution::sort_transformed_array(vec![-4, -2, 2, 4], -1, 3, 5),
        vec![-23, -5, 1, 7]
    );
    assert_eq!(
        Solution::sort_transformed_array(vec![-2, 0, 2], 1, 0, 0),
        vec![0, 4, 4]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0360")]
fn linear_flat_and_singleton() {
    assert_eq!(
        Solution::sort_transformed_array(vec![-3, 1, 1, 2], 0, -2, 1),
        vec![-3, -1, -1, 7]
    );
    assert_eq!(
        Solution::sort_transformed_array(vec![1, 2, 2], 0, 0, 5),
        vec![5, 5, 5]
    );
    assert_eq!(Solution::sort_transformed_array(vec![2], 2, 1, 0), vec![10]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0360")]
fn compare_both_curvatures_against_sorting() {
    let input = vec![-100, -99, -2, -2, -1, 0, 1, 1, 3, 100];
    for a in [-100, -1, 0, 1, 100] {
        for b in [-100, -3, 0, 5, 100] {
            let c = -73;
            let mut expected: Vec<_> = input.iter().map(|&x| a * x * x + b * x + c).collect();
            expected.sort_unstable();
            assert_eq!(
                Solution::sort_transformed_array(input.clone(), a, b, c),
                expected,
                "a={a}, b={b}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0360")]
fn vertex_outside_the_input_interval() {
    for input in [vec![2, 3, 3, 5], vec![-5, -3, -3, -2]] {
        assert_eq!(
            Solution::sort_transformed_array(input.clone(), 2, 0, 1),
            [9, 19, 19, 51]
        );
        assert_eq!(
            Solution::sort_transformed_array(input, -2, 0, 1),
            [-49, -17, -17, -7]
        );
    }
}
