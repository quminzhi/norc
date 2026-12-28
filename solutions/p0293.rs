// 293. Flip Game
// Idea: Scan adjacent pairs and clone the input for every legal move, replacing just those
// two bytes.
// Time: O(n + mn) for m legal moves on n signs. Space: O(1) auxiliary, O(mn) output.

impl Solution {
    pub fn generate_possible_next_moves(current_state: String) -> Vec<String> {
        let mut results = Vec::new();
        for (i, pair) in current_state.as_bytes().windows(2).enumerate() {
            if pair == b"++" {
                let mut next = current_state.clone();
                next.replace_range(i..i + 2, "--");
                results.push(next);
            }
        }
        results
    }
}
