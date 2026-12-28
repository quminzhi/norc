// 133. Clone Graph (Medium)
// https://leetcode.com/problems/clone-graph/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Clone the connected undirected graph reachable from the supplied node. A Link is
// Option<Rc<RefCell<Node>>>. Each node has a distinct val in 1..=n and a list of neighbors.
// There are at most 100 nodes and no loops or parallel edges. Return a new entry node with
// the same label. Every edge must lead to the corresponding copy, in any neighbor order. No
// original node may be reused or changed. An empty graph has no entry.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn clone_graph(node: Link) -> Link {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0133.rs");

struct Solution;

use std::cell::RefCell;
use std::rc::Rc;
type Vertex = Rc<RefCell<Node>>;
type Link = Option<Vertex>;
struct Node {
    val: i32,
    neighbors: Vec<Vertex>,
}
impl Node {
    fn new(val: i32) -> Vertex {
        Rc::new(RefCell::new(Self {
            val,
            neighbors: Vec::new(),
        }))
    }
}

fn check(edges: &[&[usize]]) {
    let source: Vec<_> = (1..=edges.len()).map(|v| Node::new(v as i32)).collect();
    for (node, links) in source.iter().zip(edges) {
        node.borrow_mut().neighbors = links.iter().map(|&i| source[i - 1].clone()).collect();
    }
    let copy = Solution::clone_graph(source.first().cloned());
    assert_eq!(
        copy.as_ref().map(|v| v.borrow().val),
        source.first().map(|_| 1)
    );

    // Each label must resolve to exactly one new allocation, even across back edges.
    let mut pending: Vec<_> = copy.into_iter().collect();
    let mut copies: Vec<Link> = vec![None; edges.len()];
    while let Some(node) = pending.pop() {
        let v = node.borrow().val;
        assert!((1..=edges.len() as i32).contains(&v));
        let slot = &mut copies[v as usize - 1];
        if let Some(known) = slot {
            assert!(Rc::ptr_eq(known, &node), "more than one copy of {v}");
            continue;
        }
        assert!(
            !source.iter().any(|old| Rc::ptr_eq(old, &node)),
            "original vertex reused"
        );
        pending.extend(node.borrow().neighbors.iter().cloned());
        *slot = Some(node);
    }
    let cloned: Vec<_> = copies
        .into_iter()
        .map(|v| v.expect("unreachable vertex"))
        .collect();
    for graph in [&source, &cloned] {
        for (i, node) in graph.iter().enumerate() {
            assert_eq!(node.borrow().val, (i + 1) as i32);
            let mut actual = Vec::new();
            for adj in &node.borrow().neighbors {
                let j = adj.borrow().val as usize;
                assert!(Rc::ptr_eq(adj, &graph[j - 1]));
                actual.push(j);
            }
            actual.sort_unstable();
            let mut expected = edges[i].to_vec();
            expected.sort_unstable();
            assert_eq!(actual, expected);
        }
    }
    for node in source.iter().chain(&cloned) {
        node.borrow_mut().neighbors.clear();
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0133")]
fn empty_graph_and_single_vertex() {
    check(&[]);
    check(&[&[]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0133")]
fn undirected_edges_and_cycles() {
    check(&[&[2], &[1]]);
    check(&[&[2, 4], &[1, 3], &[2, 4], &[1, 3]]);
    check(&[&[3, 2], &[1, 3], &[1, 2, 4], &[3]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0133")]
fn several_paths_to_the_same_vertex() {
    check(&[&[2, 3, 4], &[3, 1, 4], &[1, 4, 2], &[2, 3, 1]]);
    check(&[&[2, 3, 4, 5], &[1], &[1], &[1], &[1]]);
}
