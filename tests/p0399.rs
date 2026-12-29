// 399. Evaluate Division (Medium)
// https://leetcode.com/problems/evaluate-division/
//
// Each equation [a,b] specifies a / b = values[i] for named variables. Ratios are positive
// and consistent. Return the ratios requested by the queries in order. A query involving an
// unknown variable or disconnected variables has result -1.0, including an unknown variable
// divided by itself.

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
include!("cases/p0399.rs");
