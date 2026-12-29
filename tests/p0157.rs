// 157. Read N Characters Given Read4 (Easy)
// https://leetcode.com/problems/read-n-characters-given-read4/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Read up to n characters from a file in a single call to read. Copy them into the first
// positions of buf and return the actual count. The buffer has space for at least n
// characters. The only input API is reader.read4(&mut [char; 4]), which advances the file
// cursor by up to four characters, fills the start of that array and returns the count as
// usize. It returns zero at EOF. The content is ASCII.

#[allow(unused_variables)]
impl Solution {
    pub fn read(reader: &mut Reader, buf: &mut [char], n: usize) -> usize {
        todo!()
    }
}

// Local tests only
include!("cases/p0157.rs");
