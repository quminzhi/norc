// 267. Palindrome Permutation II
// Idea: Fix the optional odd-frequency character in the middle. Enumerate distinct left
// halves by decrementing frequency counts, then mirror them.
// Time: O(n + p*n) for p results and fixed alphabet. Space: O(n) excluding output.

impl Solution {
    pub fn generate_palindromes(s: String) -> Vec<String> {
        fn build(
            counts: &mut [usize; 26],
            half: &mut String,
            remaining: usize,
            middle: &str,
            out: &mut Vec<String>,
        ) {
            if remaining == 0 {
                let mut word = half.clone();
                word.push_str(middle);
                word.extend(half.chars().rev());
                out.push(word);
                return;
            }
            for i in 0..26 {
                if counts[i] > 0 {
                    counts[i] -= 1;
                    half.push((b'a' + i as u8) as char);
                    build(counts, half, remaining - 1, middle, out);
                    half.pop();
                    counts[i] += 1;
                }
            }
        }
        let mut counts = [0usize; 26];
        for b in s.bytes() {
            counts[(b - b'a') as usize] += 1;
        }
        let mut middle = String::new();
        for (i, count) in counts.iter_mut().enumerate() {
            if *count % 2 == 1 {
                middle.push((b'a' + i as u8) as char);
            }
            *count /= 2;
        }
        let mut out = vec![];
        if middle.len() <= 1 {
            build(
                &mut counts,
                &mut String::new(),
                s.len() / 2,
                &middle,
                &mut out,
            );
        }
        out
    }
}
