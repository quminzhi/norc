// 244. Shortest Word Distance II
// Idea: Index each word's sorted occurrences. Scan the queried lists together, advancing the
// smaller index.
// Time: O(total characters) expected build, O(a + b) expected query for bounded words and
// frequencies a, b. Space: O(total input characters).

struct WordDistance {
    positions: std::collections::HashMap<String, Vec<usize>>,
}
impl WordDistance {
    fn new(words_dict: Vec<String>) -> Self {
        let mut positions = std::collections::HashMap::<String, Vec<usize>>::new();
        for (i, w) in words_dict.into_iter().enumerate() {
            positions.entry(w).or_default().push(i);
        }
        Self { positions }
    }
    fn shortest(&self, word1: String, word2: String) -> i32 {
        let (a, b) = (&self.positions[&word1], &self.positions[&word2]);
        let (mut i, mut j, mut best) = (0, 0, usize::MAX);
        while i < a.len() && j < b.len() {
            best = best.min(a[i].abs_diff(b[j]));
            if a[i] < b[j] {
                i += 1;
            } else {
                j += 1;
            }
        }
        best as i32
    }
}
