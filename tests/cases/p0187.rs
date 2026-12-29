struct Solution;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0187")]
fn repeated_window_finishing_at_the_last_byte() {
    for s in ["AAAAAAAAA", "GGTACCGTAA", "AAAAAAAAAAC", "TGTGTGTGTGT"] {
        check(s, &[]);
    }
    check("AAAAAAAAAACAAAAAAAAAA", &["AAAAAAAAAA"]);
    check("GGTACCGTAAGGTACCGTAA", &["GGTACCGTAA"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0187")]
fn periodic_windows_appear_exactly_once_per_distinct_rotation() {
    let rotations = ["ACGTACGTAC", "CGTACGTACG", "GTACGTACGT", "TACGTACGTA"];
    let s = "ACGT".repeat(12);
    for count in 1..=4 {
        check(&s[..13 + count], &rotations[..count]);
    }
    check(&s, &rotations);
}
