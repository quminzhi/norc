// 299. Bulls and Cows
// Idea: Count bulls immediately. For every other position add to the two digit histograms.
// Their per-digit minima count the cows.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn get_hint(secret: String, guess: String) -> String {
        let mut bulls = 0;
        let mut need = [0; 10];
        let mut have = [0; 10];
        for (s, g) in secret.bytes().zip(guess.bytes()) {
            if s == g {
                bulls += 1;
            } else {
                need[(s - b'0') as usize] += 1;
                have[(g - b'0') as usize] += 1;
            }
        }
        let cows: i32 = need.into_iter().zip(have).map(|(x, y)| x.min(y)).sum();
        format!("{bulls}A{cows}B")
    }
}
