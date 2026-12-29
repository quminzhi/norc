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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0134")]
fn exact_balance_and_one_unit_short() {
    for (gas, cost, expected) in [
        (vec![3, 0, 1], vec![1, 1, 2], 0),
        (vec![0, 0, 10_000, 0], vec![0, 4_000, 0, 5_999], 2),
        (vec![0, 0, 10_000, 0], vec![0, 4_000, 0, 6_001], -1),
        (vec![4, 2, 0, 0], vec![5, 0, 0, 1], 1),
    ] {
        assert_eq!(
            Solution::can_complete_circuit(gas.clone(), cost),
            expected,
            "gas = {gas:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0134")]
fn small_rings_match_direct_simulation() {
    // Encode each station's net change as -1, 0, or 1. Skip ambiguous starts.
    for code in 0..3_i32.pow(5) {
        let gas: Vec<_> = (0..5).map(|i| code / 3_i32.pow(i) % 3).collect();
        let starts: Vec<_> = (0..5)
            .filter(|&start| {
                let mut tank = 0;
                (0..5).all(|step| {
                    tank += gas[(start + step) % 5] - 1;
                    tank >= 0
                })
            })
            .collect();
        if starts.len() <= 1 {
            let expected = starts.first().map_or(-1, |&i| i as i32);
            assert_eq!(
                Solution::can_complete_circuit(gas.clone(), vec![1; 5]),
                expected,
                "gas = {gas:?}"
            );
        }
    }
}
