// 355. Design Twitter (Medium)
// https://leetcode.com/problems/design-twitter/
//
// Implement a social feed. Every post has a globally unique tweet ID. A user's news feed
// contains up to 10 latest tweet IDs from that user and their current followees, newest
// first. Following reveals earlier posts, unfollowing hides them, and a user never follows
// themself. Following is idempotent and unfollowing a missing relationship has no effect.

#[cfg(not(feature = "reference"))]
struct Twitter {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Twitter {
    fn new() -> Self {
        todo!()
    }
    fn post_tweet(&mut self, user_id: i32, tweet_id: i32) {
        todo!()
    }
    fn get_news_feed(&self, user_id: i32) -> Vec<i32> {
        todo!()
    }
    fn follow(&mut self, follower_id: i32, followee_id: i32) {
        todo!()
    }
    fn unfollow(&mut self, follower_id: i32, followee_id: i32) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0355.rs");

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
