// 399. Evaluate Division (Medium)
// https://leetcode.com/problems/evaluate-division/
//
// Each equation [a,b] specifies a / b = values[i] for named variables. Ratios are positive
// and consistent. Return the ratios requested by the queries in order. A query involving an
// unknown variable or disconnected variables has result -1.0, including an unknown variable
// divided by itself.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn calc_equation(
        equations: Vec<Vec<String>>,
        values: Vec<f64>,
        queries: Vec<Vec<String>>,
    ) -> Vec<f64> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0399.rs");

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
