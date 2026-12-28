// 388. Longest Absolute File Path
// Idea: At each depth save the length of the active directory prefix including its slash. Use
// the parent prefix when a file is encountered.
// Time: O(n). Space: O(depth).

impl Solution {
    pub fn length_longest_path(input: String) -> i32 {
        let mut prefixes = vec![0];
        let mut best = 0;
        for line in input.lines() {
            let name = line.trim_start_matches('\t');
            let depth = line.len() - name.len();
            let length = prefixes[depth] + name.len();
            if name.contains('.') {
                best = best.max(length);
            } else {
                prefixes.truncate(depth + 1);
                prefixes.push(length + 1);
            }
        }
        best as i32
    }
}
