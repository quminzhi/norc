// 38. Count and Say (Medium)
// https://leetcode.com/problems/count-and-say/
//
// The first term of a sequence is the string "1". Form each next term by reading maximal runs
// of equal digits in the previous term from left to right. For each run, append its decimal
// length and then its digit. Return term n for 1 <= n <= 30. For example, a run of three ones
// followed by two twos becomes "3122".

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn count_and_say(n: i32) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0038.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0038")]
fn seed_and_first_descriptions() {
    assert_eq!(Solution::count_and_say(1), "1");
    assert_eq!(Solution::count_and_say(2), "11");
    assert_eq!(Solution::count_and_say(3), "21");
    assert_eq!(Solution::count_and_say(4), "1211");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0038")]
fn separate_repeated_runs() {
    assert_eq!(Solution::count_and_say(5), "111221");
    assert_eq!(Solution::count_and_say(6), "312211");
    assert_eq!(Solution::count_and_say(7), "13112221");
    assert_eq!(Solution::count_and_say(8), "1113213211");
    assert_eq!(Solution::count_and_say(10), "13211311123113112211");
}
