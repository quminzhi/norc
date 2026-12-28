// 291. Word Pattern II
// Idea: Backtrack over nonempty prefixes for unassigned letters, skipping prefixes already in
// use. For assigned letters consume only the stored prefix.
// Time: O(2^n * n) upper bound for text length n and a fixed alphabet. Space: O(p) for
// recursion depth p, using borrowed substrings.

impl Solution {
    pub fn word_pattern_match(pattern: String, s: String) -> bool {
        fn matches<'a>(pattern: &[u8], s: &'a str, map: &mut [Option<&'a str>; 26]) -> bool {
            let Some((&ch, rest)) = pattern.split_first() else {
                return s.is_empty();
            };
            if s.len() < pattern.len() {
                return false;
            }
            let i = (ch - b'a') as usize;
            if let Some(word) = map[i] {
                return s
                    .strip_prefix(word)
                    .is_some_and(|tail| matches(rest, tail, map));
            }
            for end in 1..=s.len() - rest.len() {
                let (word, tail) = s.split_at(end);
                if map.contains(&Some(word)) {
                    continue;
                }
                map[i] = Some(word);
                if matches(rest, tail, map) {
                    return true;
                }
                map[i] = None;
            }
            false
        }
        matches(pattern.as_bytes(), &s, &mut [None; 26])
    }
}
