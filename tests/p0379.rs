// 379. Design Phone Directory (Medium)
// https://leetcode.com/problems/design-phone-directory/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// A directory manages numbers 0 through max_numbers - 1. get assigns any free number, or
// returns -1 if full. check reports if a number is free. release frees an assigned number and
// does nothing if it is already free. Numbers supplied to check and release are valid.

#[cfg(not(feature = "reference"))]
struct PhoneDirectory {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl PhoneDirectory {
    fn new(max_numbers: i32) -> Self {
        todo!()
    }
    fn get(&mut self) -> i32 {
        todo!()
    }
    fn check(&self, number: i32) -> bool {
        todo!()
    }
    fn release(&mut self, number: i32) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0379.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0379")]
fn single_number() {
    let mut d = PhoneDirectory::new(1);
    assert!(d.check(0));
    assert_eq!(d.get(), 0);
    assert!(!d.check(0));
    assert_eq!(d.get(), -1);
    d.release(0);
    d.release(0);
    assert_eq!(d.get(), 0);
    assert_eq!(d.get(), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0379")]
fn exhaustion_and_reuse() {
    for n in [2, 3, 5, 10, 128] {
        let mut d = PhoneDirectory::new(n);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..n {
            let num = d.get();
            assert!((0..n).contains(&num) && seen.insert(num));
            assert!(!d.check(num));
        }
        assert_eq!(d.get(), -1);
        d.release(1);
        assert!(d.check(1));
        assert_eq!(d.get(), 1);
        assert_eq!(d.get(), -1);
    }
}
