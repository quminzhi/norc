struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0190")]
fn known_bit_patterns() {
    assert_eq!(Solution::reverse_bits(43_261_596), 964_176_192);
    assert_eq!(Solution::reverse_bits(2_147_483_644), 1_073_741_822);
    assert_eq!(Solution::reverse_bits(0), 0);
    assert_eq!(Solution::reverse_bits(i32::MAX - 1), i32::MAX - 1);
    assert_eq!(Solution::reverse_bits(0x0000_fffe), 0x7fff_0000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0190")]
fn each_interior_bit_mirrors_its_position() {
    for bit in 1..31 {
        assert_eq!(
            Solution::reverse_bits(1 << bit),
            1 << (31 - bit),
            "bit {bit}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0190")]
fn every_pair_of_distinct_interior_bits() {
    for a in 1..31 {
        for b in a + 1..31 {
            let n = (1 << a) | (1 << b);
            let expected = (1 << (31 - a)) | (1 << (31 - b));
            assert_eq!(Solution::reverse_bits(n), expected, "bits {a} and {b}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0190")]
fn reverse_twice_preserves_dense_and_alternating_inputs() {
    for n in [
        0x5555_5554,
        0x0f0f_0f0e,
        0x3333_3332,
        0x7f00_00fe,
        0x0123_4566,
        0x4567_89aa,
    ] {
        let reversed = Solution::reverse_bits(n);
        let expected: String = format!("{n:032b}").chars().rev().collect();
        assert_eq!(format!("{reversed:032b}"), expected);
        assert_eq!(Solution::reverse_bits(reversed), n);
    }
}
