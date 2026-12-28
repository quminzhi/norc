// 279. Perfect Squares
// Idea: For each subtotal, try every square as the last term and take the minimum over the
// already solved smaller remainders.
// Time: O(n sqrt(n)). Space: O(n).

impl Solution {
    pub fn num_squares(n: i32) -> i32 {
        let n = n as usize;
        let mut best = vec![0; n + 1];
        for total in 1..=n {
            best[total] = total as i32;
            let mut k = 1;
            while k * k <= total {
                best[total] = best[total].min(1 + best[total - k * k]);
                k += 1;
            }
        }
        best[n]
    }
}
