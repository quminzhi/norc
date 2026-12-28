// 254. Factor Combinations
// Idea: Try divisors up to the square root. Record each split and recursively factor the
// quotient with a nondecreasing lower bound.
// Time: O((R + 1) * sqrt(n)) upper bound for R answers. Space: O(log n) beyond output.

impl Solution {
    pub fn get_factors(n: i32) -> Vec<Vec<i32>> {
        fn split(n: i32, start: i32, path: &mut Vec<i32>, answers: &mut Vec<Vec<i32>>) {
            let mut d = start;
            while d <= n / d {
                if n % d == 0 {
                    path.push(d);
                    path.push(n / d);
                    answers.push(path.clone());
                    path.pop();
                    split(n / d, d, path, answers);
                    path.pop();
                }
                d += 1;
            }
        }
        let mut answers = vec![];
        split(n, 2, &mut vec![], &mut answers);
        answers
    }
}
