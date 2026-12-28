// 313. Super Ugly Number
// Idea: For each prime, keep a cursor into the generated sequence. Emit the smallest
// candidate product and advance every tied cursor. Use i64 for intermediate products.
// Time: O(nk) for k primes. Space: O(n + k).

impl Solution {
    pub fn nth_super_ugly_number(n: i32, primes: Vec<i32>) -> i32 {
        let mut seq = vec![1i64];
        let mut cursor = vec![0usize; primes.len()];
        while seq.len() < n as usize {
            let next = primes
                .iter()
                .zip(&cursor)
                .map(|(&p, &i)| i64::from(p) * seq[i])
                .min()
                .unwrap();
            seq.push(next);
            for (&p, i) in primes.iter().zip(&mut cursor) {
                if i64::from(p) * seq[*i] == next {
                    *i += 1;
                }
            }
        }
        seq[seq.len() - 1] as i32
    }
}
