// 294. Flip Game II
// Idea: Minus signs separate independent games. For each run length, removing two signs
// leaves two shorter runs. Compute the smallest excluded XOR of their Grundy values. The
// first player wins if the overall XOR is nonzero.
// Time: O(n^2). Space: O(n).

impl Solution {
    pub fn can_win(current_state: String) -> bool {
        let n = current_state.len();
        let mut grundy = vec![0usize; n + 1];
        for len in 2..=n {
            let mut reachable = vec![false; len];
            for left in 0..=len - 2 {
                let nim = grundy[left] ^ grundy[len - 2 - left];
                if nim < len {
                    reachable[nim] = true;
                }
            }
            grundy[len] = reachable.iter().position(|&x| !x).unwrap();
        }
        current_state
            .split('-')
            .fold(0, |acc, run| acc ^ grundy[run.len()])
            != 0
    }
}
