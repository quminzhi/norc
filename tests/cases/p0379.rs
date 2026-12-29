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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0379")]
fn repeated_releases_never_create_extra_numbers() {
    for n in [2, 3, 7, 32] {
        let mut d = PhoneDirectory::new(n);
        for num in 0..n {
            d.release(num);
        }
        let mut taken = std::collections::HashSet::new();
        for _ in 0..n {
            let number = d.get();
            assert!((0..n).contains(&number) && taken.insert(number));
        }
        assert_eq!(d.get(), -1);
        for number in [0, n - 1] {
            d.release(number);
            d.release(number);
        }
        assert_eq!(
            std::collections::HashSet::from([d.get(), d.get()]),
            std::collections::HashSet::from([0, n - 1])
        );
        assert_eq!(d.get(), -1);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0379")]
fn mixed_get_and_release_operations_match_a_free_set() {
    let mut d = PhoneDirectory::new(8);
    let mut free: std::collections::HashSet<_> = (0..8).collect();
    for step in 0..80 {
        if step % 3 == 0 {
            let num = step % 8;
            d.release(num);
            free.insert(num);
        } else if free.is_empty() {
            assert_eq!(d.get(), -1);
        } else {
            assert!(free.remove(&d.get()));
        }
        for num in 0..8 {
            assert_eq!(
                d.check(num),
                free.contains(&num),
                "step {step}, number {num}"
            );
        }
    }
}
