// 383. Ransom Note
// Idea: Count the magazine letters and spend one copy for every requested character. A
// missing copy ends the search.
// Time: O(m + n). Space: O(1) for the fixed alphabet.

impl Solution {
    pub fn can_construct(ransom_note: String, magazine: String) -> bool {
        let mut available = [0; 26];
        for b in magazine.bytes() {
            available[(b - b'a') as usize] += 1;
        }
        for b in ransom_note.bytes() {
            let count = &mut available[(b - b'a') as usize];
            if *count == 0 {
                return false;
            }
            *count -= 1;
        }
        true
    }
}
