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
