mod judge {
    pub struct Solution(Vec<String>);
    impl Solution {
        pub fn new(rows: &[&str]) -> Self {
            Self(rows.iter().map(|s| s.to_string()).collect())
        }
        pub fn knows(&self, a: i32, b: i32) -> bool {
            self.0[a as usize].as_bytes()[b as usize] == b'1'
        }
    }
}
use judge::Solution;

#[track_caller]
fn check(rows: &[&str], want: i32) {
    let party = Solution::new(rows);
    assert_eq!(party.knows(0, 1), rows[0].as_bytes()[1] == b'1');
    assert_eq!(party.find_celebrity(rows.len() as i32), want, "{rows:?}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0277")]
fn candidate_positions() {
    check(&["11", "01"], 1);
    check(&["100", "110", "101"], 0);
    check(&["101", "111", "001"], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0277")]
fn partial_matches() {
    check(&["10", "01"], -1);
    check(&["11", "11"], -1);
    check(&["110", "010", "001"], -1);
    check(&["110", "011", "101"], -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0277")]
fn middle_candidate_needs_both_directions() {
    check(&["1110", "0100", "0111", "0101"], 1);
    check(&["1110", "0101", "0111", "0101"], -1);
    check(&["1110", "0100", "0111", "0001"], -1);
    check(&["1011", "1110", "0010", "0111"], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0277")]
fn all_three_person_relationships() {
    for mask in 0..512 {
        let rows: Vec<String> = (0..3)
            .map(|i| {
                (0..3)
                    .map(|j| {
                        if mask & (1 << (3 * i + j)) != 0 {
                            '1'
                        } else {
                            '0'
                        }
                    })
                    .collect()
            })
            .collect();
        let celebrity = (0..3).find(|&c| {
            (0..3)
                .all(|i| i == c || (rows[c].as_bytes()[i] == b'0' && rows[i].as_bytes()[c] == b'1'))
        });
        let input: Vec<_> = rows.iter().map(String::as_str).collect();
        check(&input, celebrity.map_or(-1, |c| c as i32));
    }
}
