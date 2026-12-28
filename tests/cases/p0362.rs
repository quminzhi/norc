#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0362")]
fn window_boundary() {
    let mut c = HitCounter::new();
    assert_eq!(c.get_hits(1), 0);
    for t in 1..=3 {
        c.hit(t);
    }
    assert_eq!(c.get_hits(4), 3);
    c.hit(300);
    assert_eq!(c.get_hits(300), 4);
    assert_eq!(c.get_hits(301), 3);
    assert_eq!(c.get_hits(600), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0362")]
fn several_hits_in_one_second() {
    let mut c = HitCounter::new();
    c.hit(7);
    c.hit(7);
    c.hit(7);
    assert_eq!(c.get_hits(306), 3);
    c.hit(307);
    assert_eq!(c.get_hits(307), 1);
    assert_eq!(c.get_hits(1000), 0);
}
