// 208. Implement Trie (Prefix Tree)
// Idea: Store one trie edge per character and mark word endings. A prefix only needs the path
// to exist.
// Time: O(L) expected per operation on L letters. Space: O(total inserted letters) for the
// trie.
// Rust focus: Lifetime elision ties the reference returned by walk to &self, independent of text.

#[derive(Default)]
struct Trie {
    children: std::collections::HashMap<u8, Trie>,
    terminal: bool,
}
impl Trie {
    fn new() -> Self {
        Self::default()
    }
    fn insert(&mut self, word: String) {
        let mut node = self;
        for ch in word.bytes() {
            node = node.children.entry(ch).or_default();
        }
        node.terminal = true;
    }
    fn walk(&self, text: &str) -> Option<&Self> {
        text.bytes()
            .try_fold(self, |node, ch| node.children.get(&ch))
    }
    fn search(&self, word: String) -> bool {
        self.walk(&word).is_some_and(|node| node.terminal)
    }
    fn starts_with(&self, prefix: String) -> bool {
        self.walk(&prefix).is_some()
    }
}
