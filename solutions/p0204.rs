// 204. Count Primes
// Idea: Sieve the range by marking multiples of each prime. Start at its square because
// smaller multiples already have a smaller prime factor.
// Time: O(n log log n). Space: O(n).

impl Solution {
    pub fn count_primes(n: i32) -> i32 {
        let n = n as usize;
        if n < 3 {
            return 0;
        }
        let mut prime = vec![true; n];
        let mut p = 2;
        while p * p < n {
            if prime[p] {
                for multiple in (p * p..n).step_by(p) {
                    prime[multiple] = false;
                }
            }
            p += 1;
        }
        prime[2..].iter().filter(|&&b| b).count() as i32
    }
}
