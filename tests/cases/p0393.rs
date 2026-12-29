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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0393")]
fn every_lead_byte_with_complete_or_missing_continuations() {
    // This problem validates byte structure only, including 0xc0 and 0xf7 leads.
    for lead in 0..=255 {
        for count in 0..=3 {
            let mut bytes = vec![lead];
            bytes.extend(vec![0x80; count]);
            let valid = matches!(
                (lead, count),
                (0..=127, 0) | (192..=223, 1) | (224..=239, 2) | (240..=247, 3)
            );
            assert_eq!(
                Solution::valid_utf8(bytes),
                valid,
                "lead {lead}, extra bytes {count}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0393")]
fn continuation_must_have_exactly_the_prefix_10() {
    for b in 0..=255 {
        let valid = (128..=191).contains(&b);
        for position in 2..=4 {
            let mut sequence = vec![0, 240, 128, 191, 128, 127, 192, 128];
            sequence[position] = b;
            assert_eq!(
                Solution::valid_utf8(sequence),
                valid,
                "byte {b} at {position}"
            );
        }
    }
}
