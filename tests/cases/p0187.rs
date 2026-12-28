struct Solution;

fn check(s: &str, expected: &[&str]) {
    let mut actual = Solution::find_repeated_dna_sequences(s.to_owned());
    let mut expected = expected.to_vec();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0187")]
fn overlapping_windows() {
    check(
        "AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT",
        &["AAAAACCCCC", "CCCCCAAAAA"],
    );
    check("AAAAAAAAAAA", &["AAAAAAAAAA"]);
    check("ACACACACACACA", &["ACACACACAC", "CACACACACA"]);
    check(&"G".repeat(100_000), &["GGGGGGGGGG"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0187")]
fn short_or_unique_sequences() {
    check("A", &[]);
    check("ACGTACGTAC", &[]);
    check("AAAACCCCGGGGTTTT", &[]);
}
