struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn examples() {
    assert!(Solution::can_jump(vec![2, 3, 1, 1, 4]));
    assert!(!Solution::can_jump(vec![3, 2, 1, 0, 4]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn short_and_blocked() {
    assert!(Solution::can_jump(vec![0]));
    assert!(!Solution::can_jump(vec![0, 1]));
    assert!(Solution::can_jump(vec![1, 0]));
    assert!(!Solution::can_jump(vec![1, 0, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn skip_zeroes() {
    assert!(Solution::can_jump(vec![2, 0, 2, 0, 0]));
    assert!(!Solution::can_jump(vec![2, 0, 0, 1]));
    assert!(Solution::can_jump(vec![5, 0, 0]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn all_small_jump_limits_against_reachability() {
    for mut code in 0..3_usize.pow(7) {
        let nums: Vec<_> = (0..7)
            .map(|_| {
                let jump = code % 3;
                code /= 3;
                jump as i32
            })
            .collect();
        let mut reachable = [false; 7];
        reachable[0] = true;
        for i in 1..nums.len() {
            reachable[i] = (0..i).any(|j| reachable[j] && j + nums[j] as usize >= i);
        }
        assert_eq!(Solution::can_jump(nums.clone()), reachable[6], "{nums:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn a_large_jump_is_useless_if_unreachable() {
    assert!(!Solution::can_jump(vec![1, 0, 100_000, 0]));
    assert!(!Solution::can_jump(vec![3, 2, 0, 0, 99]));
    assert!(Solution::can_jump(vec![3, 2, 2, 0, 0]));
    let mut nums = vec![1; 10_000];
    nums[9_998] = 0;
    assert!(!Solution::can_jump(nums.clone()));
    nums[0] = 9_999;
    assert!(Solution::can_jump(nums));
}
