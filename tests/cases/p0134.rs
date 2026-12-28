struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0134")]
fn wrap_around_the_ring() {
    assert_eq!(
        Solution::can_complete_circuit(vec![1, 2, 3, 4, 5], vec![3, 4, 5, 1, 2]),
        3
    );
    assert_eq!(
        Solution::can_complete_circuit(vec![0, 0, 4], vec![1, 1, 2]),
        2
    );
    assert_eq!(
        Solution::can_complete_circuit(vec![4, 0, 0], vec![1, 2, 1]),
        0
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0134")]
fn not_enough_fuel() {
    assert_eq!(
        Solution::can_complete_circuit(vec![2, 3, 4], vec![3, 4, 3]),
        -1
    );
    assert_eq!(
        Solution::can_complete_circuit(vec![1, 1, 0], vec![0, 2, 1]),
        -1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0134")]
fn one_station() {
    assert_eq!(Solution::can_complete_circuit(vec![0], vec![0]), 0);
    assert_eq!(Solution::can_complete_circuit(vec![3], vec![2]), 0);
    assert_eq!(Solution::can_complete_circuit(vec![2], vec![3]), -1);
}
