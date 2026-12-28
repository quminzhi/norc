struct Solution;

fn check(n: i32, edges: Vec<Vec<i32>>) {
    let order = Solution::find_order(n, edges.clone());
    assert_eq!(order.len(), n as usize);
    let mut positions = vec![None; n as usize];
    for (i, c) in order.into_iter().enumerate() {
        assert!((0..n).contains(&c));
        assert_eq!(positions[c as usize].replace(i), None, "duplicate course");
    }
    for e in edges {
        assert!(
            positions[e[1] as usize] < positions[e[0] as usize],
            "violated prerequisite {e:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0210")]
fn multiple_orders() {
    check(1, vec![]);
    check(4, vec![]);
    check(2, vec![vec![1, 0]]);
    check(5, vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]]);
    check(3, vec![vec![0, 1], vec![1, 2]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0210")]
fn cyclic_component() {
    assert!(Solution::find_order(2, vec![vec![0, 1], vec![1, 0]]).is_empty());
    assert!(Solution::find_order(4, vec![vec![1, 3], vec![3, 1], vec![2, 0]]).is_empty());
}
