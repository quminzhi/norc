// 93. Restore IP Addresses
// Idea: Try one to three digits per octet, pruning leading zeroes, out-of-range values and impossible suffix lengths.
// Time: O(3^4) for four fixed octets. Space: O(1) auxiliary.

impl Solution {
    pub fn restore_ip_addresses(s: String) -> Vec<String> {
        fn split<'a>(s: &'a str, parts: &mut Vec<&'a str>, out: &mut Vec<String>) {
            let left = 4 - parts.len();
            if s.len() < left || s.len() > 3 * left {
                return;
            }
            if left == 0 {
                out.push(parts.join("."));
                return;
            }
            for len in 1..=3.min(s.len()) {
                if len > 1 && s.starts_with('0') {
                    break;
                }
                let (part, rest) = s.split_at(len);
                if part.parse::<u8>().is_err() {
                    break;
                }
                parts.push(part);
                split(rest, parts, out);
                parts.pop();
            }
        }
        let mut result = Vec::new();
        split(&s, &mut Vec::new(), &mut result);
        result
    }
}
