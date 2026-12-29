struct Solution;

#[track_caller]
fn check(pairs: &[(&str, &str)], values: Vec<f64>, queries: &[(&str, &str, f64)]) {
    let equations = pairs
        .iter()
        .map(|&(a, b)| vec![a.to_owned(), b.to_owned()])
        .collect();
    let inputs = queries
        .iter()
        .map(|&(a, b, _)| vec![a.to_owned(), b.to_owned()])
        .collect();
    let actual = Solution::calc_equation(equations, values, inputs);
    assert_eq!(actual.len(), queries.len());
    for (&(a, b, want), got) in queries.iter().zip(actual) {
        assert!(
            (want - got).abs() <= 1e-5,
            "{a}/{b} returned {got}, expected {want}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0399")]
fn direct_reverse_and_transitive() {
    check(
        &[("a", "b"), ("b", "c")],
        vec![2.0, 3.0],
        &[
            ("a", "c", 6.),
            ("b", "a", 0.5),
            ("c", "a", 1. / 6.),
            ("b", "c", 3.),
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0399")]
fn unknowns_components_and_cycles() {
    check(
        &[("x", "xy"), ("b", "c")],
        vec![0.4, 1.],
        &[
            ("x", "x", 1.),
            ("z", "z", -1.),
            ("xy", "z", -1.),
            ("b", "x", -1.),
        ],
    );
    check(
        &[("a", "b"), ("b", "c"), ("a", "c")],
        vec![2., 4., 8.],
        &[("c", "b", 0.25), ("a", "c", 8.)],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0399")]
fn alternating_edge_directions_and_repeated_queries() {
    check(
        &[("a1", "b2"), ("c3", "b2"), ("c3", "d4"), ("e5", "d4")],
        vec![2., 4., 3., 0.5],
        &[
            ("a1", "e5", 3.),
            ("e5", "a1", 1. / 3.),
            ("a1", "c3", 0.5),
            ("b2", "d4", 0.75),
            ("c3", "e5", 6.),
            ("a1", "e5", 3.),
            ("e5", "e5", 1.),
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0399")]
fn consistent_cycle_with_a_separate_component() {
    check(
        &[("ab", "b"), ("b", "bc"), ("bc", "ab"), ("x", "y")],
        vec![0.25, 2., 2., 5.],
        &[
            ("ab", "bc", 0.5),
            ("bc", "b", 0.5),
            ("bc", "x", -1.),
            ("y", "ab", -1.),
            ("a", "ab", -1.),
            ("y", "x", 0.2),
            ("abc", "abc", -1.),
        ],
    );
}
