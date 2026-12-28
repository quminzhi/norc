// 288. Unique Word Abbreviation
// Idea: Key entries by first letter, last letter and length. Store the only distinct word for
// that key, or None once a collision occurs.
// Time: O(L) expected construction for L total letters, O(w) per query of length w. Space:
// O(L).

struct ValidWordAbbr {
    entries: std::collections::HashMap<(u8, usize, u8), Option<String>>,
}
impl ValidWordAbbr {
    fn key(word: &str) -> (u8, usize, u8) {
        let s = word.as_bytes();
        (s[0], s.len(), s[s.len() - 1])
    }
    fn new(dictionary: Vec<String>) -> Self {
        let mut entries = std::collections::HashMap::new();
        for word in dictionary {
            entries
                .entry(Self::key(&word))
                .and_modify(|slot: &mut Option<String>| {
                    if slot.as_ref() != Some(&word) {
                        *slot = None;
                    }
                })
                .or_insert(Some(word));
        }
        Self { entries }
    }
    fn is_unique(&self, word: String) -> bool {
        match self.entries.get(&Self::key(&word)) {
            None => true,
            Some(existing) => existing.as_ref() == Some(&word),
        }
    }
}
