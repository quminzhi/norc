struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0293")]
fn overlapping_and_disjoint_moves() {
    let mut items = Solution::generate_possible_next_moves("++++".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec!["++--".to_owned(), "+--+".to_owned(), "--++".to_owned()]
    );
    let mut items = Solution::generate_possible_next_moves("++-++".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["++---".to_owned(), "---++".to_owned()]);
    let mut items = Solution::generate_possible_next_moves("-++-".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["----".to_owned()]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0293")]
fn no_or_one_move() {
    let mut items = Solution::generate_possible_next_moves("++".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["--".to_owned()]);
    let mut items = Solution::generate_possible_next_moves("+".to_owned());
    items.sort_unstable();
    assert_eq!(items, Vec::<String>::new());
    let mut items = Solution::generate_possible_next_moves("+-+-".to_owned());
    items.sort_unstable();
    assert_eq!(items, Vec::<String>::new());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0293")]
fn moves_at_outer_edges_and_in_unequal_runs() {
    for (input, mut expected) in [
        ("++--+++", vec!["----+++", "++----+", "++--+--"]),
        ("-+++-", vec!["---+-", "-+---"]),
        ("--++", vec!["----"]),
        ("++--", vec!["----"]),
        ("---", vec![]),
    ] {
        let mut actual = Solution::generate_possible_next_moves(input.into());
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected, "{input}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0293")]
fn each_legal_pair_is_flipped_once() {
    for mask in 0..128 {
        let state: String = (0..7)
            .map(|i| if mask & (1 << i) != 0 { '+' } else { '-' })
            .collect();
        let mut remaining: std::collections::BTreeSet<_> = state
            .as_bytes()
            .windows(2)
            .enumerate()
            .filter(|(_, pair)| *pair == b"++")
            .map(|(i, _)| i)
            .collect();
        for next in Solution::generate_possible_next_moves(state.clone()) {
            assert_eq!(next.len(), state.len());
            let i = next
                .bytes()
                .zip(state.bytes())
                .position(|(a, b)| a != b)
                .expect("a move must change the state");
            assert!(remaining.remove(&i), "{state} -> {next}");
            assert_eq!(next, format!("{}--{}", &state[..i], &state[i + 2..]));
        }
        assert!(remaining.is_empty(), "{state}");
    }
}
