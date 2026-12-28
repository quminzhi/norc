// 67. Add Binary
// Idea: Read both strings from the right, emit each low bit and pass the carry to the next position.
// Time: O(m + n). Space: O(max(m, n)) for the result.

impl Solution {
    pub fn add_binary(a: String, b: String) -> String {
        let mut output = Vec::with_capacity(a.len().max(b.len()) + 1);
        let mut a = a.bytes().rev();
        let mut b = b.bytes().rev();
        let mut carry = 0;
        while a.len() > 0 || b.len() > 0 || carry > 0 {
            let sum = (a.next().unwrap_or(b'0') - b'0') + (b.next().unwrap_or(b'0') - b'0') + carry;
            output.push(b'0' + (sum & 1));
            carry = sum >> 1;
        }
        output.reverse();
        String::from_utf8(output).unwrap()
    }
}
