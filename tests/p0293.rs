// 293. Flip Game (Easy)
// https://leetcode.com/problems/flip-game/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Given a string made of plus and minus signs, return every string obtainable by replacing
// exactly one adjacent pair of plus signs with two minus signs. Return an empty vector if no
// move exists. Result order is arbitrary.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn generate_possible_next_moves(current_state: String) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0293.rs");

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
