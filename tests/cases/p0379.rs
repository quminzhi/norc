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
