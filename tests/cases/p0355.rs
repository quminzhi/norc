#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0355")]
fn history_visibility_and_idempotence() {
    let mut t = Twitter::new();
    assert!(t.get_news_feed(1).is_empty());
    t.post_tweet(1, 50);
    t.post_tweet(2, 4);
    assert_eq!(t.get_news_feed(1), [50]);
    t.follow(1, 2);
    t.follow(1, 2);
    assert_eq!(t.get_news_feed(1), [4, 50]);
    assert_eq!(t.get_news_feed(2), [4]);
    t.unfollow(1, 2);
    t.unfollow(1, 2);
    assert_eq!(t.get_news_feed(1), [50]);
    t.follow(1, 2);
    assert_eq!(t.get_news_feed(1), [4, 50]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0355")]
fn at_most_ten_across_authors() {
    let mut t = Twitter::new();
    t.follow(3, 1);
    t.follow(3, 2);
    for i in 1..=24 {
        t.post_tweet(1 + i % 2, i);
    }
    assert_eq!(t.get_news_feed(3), (15..=24).rev().collect::<Vec<_>>());
    assert_eq!(t.get_news_feed(1), [24, 22, 20, 18, 16, 14, 12, 10, 8, 6]);
    t.post_tweet(3, 90);
    assert_eq!(t.get_news_feed(3), [90, 24, 23, 22, 21, 20, 19, 18, 17, 16]);
}
