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

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0157")]
fn all_file_and_request_remainders() {
    let file = "ab0Cd1Ef2Gh3Ij4Kl5Mn6Op7";
    for length in 1..=file.len() {
        for n in 1..=length + 5 {
            check(&file[..length], n);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0157")]
fn request_length_is_independent_of_buffer_capacity() {
    for n in [1, 3, 4, 5, 7, 9, 13, 16] {
        let text = "a01Xb23Yc45Z";
        let mut buffer = ['?'; 20];
        let actual = Solution::read(&mut Reader::new(text), &mut buffer, n);
        assert_eq!(actual, n.min(text.len()));
        assert_eq!(buffer[..actual].iter().collect::<String>(), &text[..actual]);
    }
}
