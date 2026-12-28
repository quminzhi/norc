// 71. Simplify Path
// Idea: Maintain a stack of path components, popping one parent for each double dot.
// Time: O(n). Space: O(n).

impl Solution {
    pub fn simplify_path(path: String) -> String {
        let mut parts = Vec::new();
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                name => parts.push(name),
            }
        }
        format!("/{}", parts.join("/"))
    }
}
