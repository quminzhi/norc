// 247. Strobogrammatic Number II
// Idea: Fill symmetric positions with valid pairs. Exclude an outer zero and require a
// self-rotating middle digit.
// Time: O(n * R) for R results. Space: O(n) beyond output.

impl Solution {
    pub fn find_strobogrammatic(n: i32) -> Vec<String> {
        fn generate(buf: &mut [u8], i: usize, answers: &mut Vec<String>) {
            if i >= buf.len().div_ceil(2) {
                answers.push(String::from_utf8(buf.to_vec()).unwrap());
                return;
            }
            let j = buf.len() - 1 - i;
            for &(a, b) in &[
                (b'0', b'0'),
                (b'1', b'1'),
                (b'6', b'9'),
                (b'8', b'8'),
                (b'9', b'6'),
            ] {
                if (i == 0 && j > 0 && a == b'0') || (i == j && a != b) {
                    continue;
                }
                buf[i] = a;
                buf[j] = b;
                generate(buf, i + 1, answers);
            }
        }
        let mut answers = vec![];
        generate(&mut vec![0; n as usize], 0, &mut answers);
        answers
    }
}
