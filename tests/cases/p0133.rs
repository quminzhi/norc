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

#[track_caller]
fn check(edges: &[&[usize]]) {
    check_from(edges, 0);
}

fn check_from(edges: &[&[usize]], entry: usize) {
    let source: Vec<_> = (1..=edges.len()).map(|v| Node::new(v as i32)).collect();
    for (node, links) in source.iter().zip(edges) {
        node.borrow_mut().neighbors = links.iter().map(|&i| source[i - 1].clone()).collect();
    }
    let copy = Solution::clone_graph(source.get(entry).cloned());
    assert_eq!(
        copy.as_ref().map(|v| v.borrow().val),
        source.get(entry).map(|_| entry as i32 + 1)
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0133")]
fn entry_label_is_not_always_one() {
    let edges: &[&[usize]] = &[&[2, 3], &[1, 3], &[1, 2, 4], &[3, 5], &[4]];
    for i in 1..edges.len() {
        check_from(edges, i);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0133")]
fn long_ring_and_many_back_edges() {
    for n in [7, 24, 100] {
        let edges: Vec<_> = (0..n)
            .map(|i| vec![(i + n - 1) % n + 1, (i + 1) % n + 1])
            .collect();
        check(&edges.iter().map(Vec::as_slice).collect::<Vec<_>>());
    }
    let clique: Vec<_> = (1..=16)
        .map(|i| (1..=16).filter(|&j| j != i).collect::<Vec<_>>())
        .collect();
    check(&clique.iter().map(Vec::as_slice).collect::<Vec<_>>());
}
