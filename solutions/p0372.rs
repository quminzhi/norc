// 372. Super Pow
// Idea: Appending digit d changes exponent e to 10e + d. Raise the previous residue to the
// tenth power and multiply by the base to power d.
// Time: O(number of digits). Space: O(1).

impl Solution {
    pub fn super_pow(a: i32, b: Vec<i32>) -> i32 {
        const MOD: i32 = 1337;
        fn power(x: i32, exponent: i32) -> i32 {
            (0..exponent).fold(1, |value, _| value * x % MOD)
        }
        let base = a % MOD;
        b.into_iter().fold(1, |result, digit| {
            power(result, 10) * power(base, digit) % MOD
        })
    }
}
