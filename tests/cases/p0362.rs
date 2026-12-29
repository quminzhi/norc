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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0362")]
fn a_query_does_not_consume_hits() {
    let mut counter = HitCounter::new();
    for t in [1, 1, 2, 2, 2, 299, 300] {
        counter.hit(t);
    }
    for (time, count) in [
        (300, 7),
        (300, 7),
        (301, 5),
        (302, 2),
        (598, 2),
        (599, 1),
        (600, 0),
    ] {
        assert_eq!(counter.get_hits(time), count, "t={time}");
    }
    counter.hit(600);
    assert_eq!(counter.get_hits(600), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0362")]
fn reused_time_slots_and_large_gaps() {
    let mut counter = HitCounter::new();
    let mut log = Vec::new();
    for t in [
        9,
        10,
        308,
        309,
        310,
        609,
        1210,
        999_999_700,
        999_999_999,
        1_000_000_000,
    ] {
        for _ in 0..=t % 5 {
            log.push(t);
            counter.hit(t);
        }
        let expected = log.iter().filter(|&&when| t - when < 300).count();
        assert_eq!(counter.get_hits(t), expected as i32, "hits {log:?}");
    }
}
