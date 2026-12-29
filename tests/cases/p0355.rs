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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0355")]
fn follows_are_directed_and_do_not_include_friends_of_friends() {
    let mut t = Twitter::new();
    t.follow(1, 2);
    t.follow(2, 3);
    t.post_tweet(3, 10);
    t.post_tweet(2, 99);
    t.post_tweet(1, 1);
    assert_eq!(t.get_news_feed(1), [1, 99]);
    assert_eq!(t.get_news_feed(2), [99, 10]);
    assert_eq!(t.get_news_feed(3), [10]);
    t.follow(2, 1);
    // Following someone must leave that person's existing follows intact.
    assert_eq!(t.get_news_feed(1), [1, 99]);
    assert_eq!(t.get_news_feed(2), [1, 99, 10]);
    t.unfollow(1, 2);
    assert_eq!(t.get_news_feed(2), [1, 99, 10]);
    assert_eq!(t.get_news_feed(1), [1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0355")]
fn removing_a_prolific_author_refills_the_feed() {
    let mut t = Twitter::new();
    for id in (1..=12).rev() {
        t.post_tweet(3, id);
    }
    t.follow(1, 2);
    t.follow(1, 3);
    for id in 40..49 {
        t.post_tweet(2, id);
    }
    t.post_tweet(1, 100);
    assert_eq!(
        t.get_news_feed(1),
        [100, 48, 47, 46, 45, 44, 43, 42, 41, 40]
    );
    t.unfollow(1, 2);
    assert_eq!(t.get_news_feed(1), [100, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    t.follow(1, 2);
    assert_eq!(
        t.get_news_feed(1),
        [100, 48, 47, 46, 45, 44, 43, 42, 41, 40]
    );
}
