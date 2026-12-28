// 72. Edit Distance
// Idea: Roll the prefix edit distances over the shorter word, keeping the previous diagonal for replacement.
// Time: O((m + 1) * (n + 1)). Space: O(min(m, n) + 1).

impl Solution {
    pub fn min_distance(word1: String, word2: String) -> i32 {
        let (mut a, mut b) = (word1.as_bytes(), word2.as_bytes());
        if a.len() < b.len() {
            std::mem::swap(&mut a, &mut b);
        }
        let mut costs: Vec<i32> = (0..=b.len() as i32).collect();
        for (i, &ca) in a.iter().enumerate() {
            let mut diagonal = costs[0];
            costs[0] = i as i32 + 1;
            for (j, &cb) in b.iter().enumerate() {
                let above = costs[j + 1];
                costs[j + 1] = if ca == cb {
                    diagonal
                } else {
                    1 + diagonal.min(above).min(costs[j])
                };
                diagonal = above;
            }
        }
        costs[b.len()]
    }
}
