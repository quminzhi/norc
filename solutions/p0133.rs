// 133. Clone Graph
// Idea: Cache each new vertex by its unique label before following edges to handle cycles.
// Time: O(V + E) expected. Space: O(V) excluding the clone.

use std::collections::HashMap;

impl Solution {
    pub fn clone_graph(node: Link) -> Link {
        fn visit(node: &Vertex, copies: &mut HashMap<i32, Vertex>) -> Vertex {
            let node = node.borrow();
            if let Some(copy) = copies.get(&node.val) {
                return copy.clone();
            }
            let copy = Node::new(node.val);
            copies.insert(node.val, copy.clone());
            let neighbors = node.neighbors.iter().map(|n| visit(n, copies)).collect();
            copy.borrow_mut().neighbors = neighbors;
            copy
        }
        node.map(|start| visit(&start, &mut HashMap::new()))
    }
}
