struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0323")]
fn isolated_vertices() {
    assert_eq!(Solution::count_components(1, vec![]), 1);
    assert_eq!(Solution::count_components(5, vec![]), 5);
    assert_eq!(Solution::count_components(5, vec![vec![3, 4]]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0323")]
fn cycles_and_bridges() {
    assert_eq!(
        Solution::count_components(5, vec![vec![0, 1], vec![1, 2], vec![3, 4]]),
        2
    );
    assert_eq!(
        Solution::count_components(4, vec![vec![0, 1], vec![1, 2], vec![2, 0], vec![3, 2]]),
        1
    );
    assert_eq!(
        Solution::count_components(6, vec![vec![2, 1], vec![0, 2], vec![3, 4], vec![5, 4]]),
        2
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0323")]
fn disjoint_cycles_before_and_after_a_bridge() {
    for size in 3..=9 {
        let mut edges = Vec::new();
        for offset in [0, size] {
            for i in 0..size {
                edges.push(vec![offset + (i + 1) % size, offset + i]);
            }
        }
        let n = 2 * size + 1;
        assert_eq!(Solution::count_components(n, edges.clone()), 3);
        edges.push(vec![size + 1, 0]);
        assert_eq!(Solution::count_components(n, edges.clone()), 2);
        edges.push(vec![2 * size, 2 * size - 1]);
        assert_eq!(Solution::count_components(n, edges), 1);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0323")]
fn every_graph_on_five_vertices() {
    // Merge labels by scanning all five vertices, independent of edge order.
    for mask in 0..1024 {
        let mut labels = [0, 1, 2, 3, 4];
        let mut edges = Vec::new();
        let mut bit = 1;
        for i in 0..5 {
            for j in i + 1..5 {
                if mask & bit != 0 {
                    edges.push(vec![i as i32, j as i32]);
                    let (old, new) = (labels[i], labels[j]);
                    for label in &mut labels {
                        if *label == old {
                            *label = new;
                        }
                    }
                }
                bit <<= 1;
            }
        }
        let count = labels
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        assert_eq!(
            Solution::count_components(5, edges),
            count as i32,
            "mask={mask}"
        );
    }
}
