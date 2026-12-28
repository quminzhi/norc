// 91. Decode Ways
// Idea: Use the last two prefix counts, adding contributions only for valid one- and two-digit codes.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn num_decodings(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut before = 1_i32;
        let mut ways = i32::from(bytes[0] != b'0');
        for pair in bytes.windows(2) {
            let mut next = if pair[1] != b'0' { ways } else { 0 };
            if pair[0] == b'1' || (pair[0] == b'2' && pair[1] <= b'6') {
                // A later invalid suffix can still reduce an oversized prefix count to zero.
                next = next.saturating_add(before);
            }
            (before, ways) = (ways, next);
        }
        ways
    }
}
