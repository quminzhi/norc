struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0393")]
fn widths() {
    assert!(Solution::valid_utf8(vec![0, 127]));
    assert!(Solution::valid_utf8(vec![197, 130, 1]));
    assert!(Solution::valid_utf8(vec![226, 130, 172]));
    assert!(Solution::valid_utf8(vec![240, 159, 152, 128]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0393")]
fn broken_sequences() {
    assert!(!Solution::valid_utf8(vec![235, 140, 4]));
    assert!(!Solution::valid_utf8(vec![128]));
    assert!(!Solution::valid_utf8(vec![255]));
    assert!(!Solution::valid_utf8(vec![248, 128, 128, 128, 128]));
    assert!(!Solution::valid_utf8(vec![1, 240, 159, 152]));
}
