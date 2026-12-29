struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0294")]
fn winning_and_losing_runs() {
    assert!(Solution::can_win("++".to_owned()));
    assert!(Solution::can_win("+++".to_owned()));
    assert!(Solution::can_win("++++".to_owned()));
    assert!(!Solution::can_win("+++++".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0294")]
fn separated_runs() {
    assert!(!Solution::can_win("+".to_owned()));
    assert!(!Solution::can_win("----".to_owned()));
    assert!(!Solution::can_win("++-++".to_owned()));
    assert!(Solution::can_win("++--+".to_owned()));
    assert!(Solution::can_win("++-++-++".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0294")]
fn symmetric_runs_and_an_extra_pair() {
    for len in 2..=10 {
        let run = "+".repeat(len);
        assert!(!Solution::can_win(format!("{run}--{run}")));
        assert!(Solution::can_win(format!("{run}--{run}-++")));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0294")]
fn small_boards_match_direct_game_tree_search() {
    fn winning(bits: u16) -> bool {
        (0..7).any(|i| {
            let pair = 3 << i;
            bits & pair == pair && !winning(bits ^ pair)
        })
    }
    for mask in 0..256 {
        let state: String = (0..8)
            .map(|i| if mask & (1 << i) != 0 { '+' } else { '-' })
            .collect();
        assert_eq!(Solution::can_win(state.clone()), winning(mask), "{state}");
    }
}
