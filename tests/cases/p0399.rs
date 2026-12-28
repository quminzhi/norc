struct Solution;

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
