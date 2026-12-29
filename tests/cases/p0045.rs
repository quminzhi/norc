struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn examples() {
    assert_eq!(Solution::jump(vec![2, 3, 1, 1, 4]), 2);
    assert_eq!(Solution::jump(vec![2, 3, 0, 1, 4]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn already_there_or_one_jump() {
    assert_eq!(Solution::jump(vec![0]), 0);
    assert_eq!(Solution::jump(vec![9]), 0);
    assert_eq!(Solution::jump(vec![1, 0]), 1);
    assert_eq!(Solution::jump(vec![5, 0, 0, 0]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn choose_a_landing_index() {
    assert_eq!(Solution::jump(vec![1, 1, 1, 1, 1]), 4);
    assert_eq!(Solution::jump(vec![2, 4, 0, 0, 0, 0]), 2);
    assert_eq!(Solution::jump(vec![2, 1, 2, 0, 1]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn short_reachable_boards_against_minimum_path_lengths() {
    for mut code in 0..4_usize.pow(6) {
        let steps: Vec<_> = (0..6)
            .map(|_| {
                let x = code % 4;
                code /= 4;
                x as i32
            })
            .collect();
        let mut distance = [7; 6];
        distance[0] = 0;
        for to in 1..steps.len() {
            for from in 0..to {
                if steps[from] as usize >= to - from {
                    distance[to] = distance[to].min(distance[from] + 1);
                }
            }
        }
        if distance[5] < 7 {
            assert_eq!(Solution::jump(steps.clone()), distance[5], "{steps:?}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0045")]
fn long_paths_and_overshoot() {
    assert_eq!(Solution::jump(vec![1; 10_000]), 9_999);
    assert_eq!(Solution::jump(vec![2; 10_000]), 5_000);
    assert_eq!(Solution::jump(vec![1000; 10_000]), 10);
    assert_eq!(Solution::jump(vec![3, 0, 7, 1, 0, 0, 0, 0]), 2);
    assert_eq!(Solution::jump(vec![1, 2, 0, 1, 2, 0, 1]), 4);
}
