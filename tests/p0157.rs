// 157. Read N Characters Given Read4 (Easy)
// https://leetcode.com/problems/read-n-characters-given-read4/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Read up to n characters from a file in a single call to read. Copy them into the first
// positions of buf and return the actual count. The buffer has space for at least n
// characters. The only input API is reader.read4(&mut [char; 4]), which advances the file
// cursor by up to four characters, fills the start of that array and returns the count as
// usize. It returns zero at EOF. The content is ASCII.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn read(reader: &mut Reader, buf: &mut [char], n: usize) -> usize {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0157.rs");

struct Solution;

mod input {
    pub struct Reader(std::vec::IntoIter<char>);
    impl Reader {
        pub fn new(s: &str) -> Self {
            Self(s.chars().collect::<Vec<_>>().into_iter())
        }
        pub fn read4(&mut self, buf4: &mut [char; 4]) -> usize {
            for (i, dst) in buf4.iter_mut().enumerate() {
                let Some(ch) = self.0.next() else { return i };
                *dst = ch;
            }
            4
        }
    }
}
use input::Reader;

#[test]
fn read4_fixture_stops_at_eof() {
    let mut reader = Reader::new("abcde");
    let mut buf = [' '; 4];
    assert_eq!(reader.read4(&mut buf), 4);
    assert_eq!(buf, ['a', 'b', 'c', 'd']);
    assert_eq!(reader.read4(&mut buf), 1);
    assert_eq!(buf[0], 'e');
    assert_eq!(reader.read4(&mut buf), 0);
}

fn check(file: &str, n: usize) {
    let mut buffer = vec!['?'; n];
    let actual = Solution::read(&mut Reader::new(file), &mut buffer, n);
    let expected = file.chars().take(n).collect::<Vec<_>>();
    assert_eq!(actual, expected.len());
    assert_eq!(&buffer[..actual], expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0157")]
fn ends_before_the_requested_length() {
    check("", 3);
    check("abc", 7);
    check("abcdefgh", 12);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0157")]
fn stop_mid_block() {
    check("abcde", 1);
    check("abcdefghij", 6);
    check("123456789", 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0157")]
fn at_or_near_block_boundaries() {
    for n in 1..=13 {
        check("0123456789ab", n);
    }
    check("a", 1);
}
