// 211. Design Add and Search Words Data Structure
// Idea: Store a trie and follow one edge per literal. At a dot, try every child with the rest
// of the pattern.
// Time: O(L) expected insert, O(L * 26^d) search for d dots. Space: O(total letters) storage,
// O(L) search stack.

#[derive(Default)]
struct WordDictionary {
    children: std::collections::HashMap<u8, WordDictionary>,
    word: bool,
}
impl WordDictionary {
    fn new() -> Self {
        Self::default()
    }
    fn add_word(&mut self, word: String) {
        let mut node = self;
        for c in word.bytes() {
            node = node.children.entry(c).or_default();
        }
        node.word = true;
    }
    fn search(&self, word: String) -> bool {
        fn matches(node: &WordDictionary, pattern: &[u8]) -> bool {
            match pattern {
                [] => node.word,
                [b'.', rest @ ..] => node.children.values().any(|child| matches(child, rest)),
                [letter, rest @ ..] => node
                    .children
                    .get(letter)
                    .is_some_and(|child| matches(child, rest)),
            }
        }
        matches(self, word.as_bytes())
    }
}
