// 355. Design Twitter (Medium)
// https://leetcode.com/problems/design-twitter/
//
// Implement a social feed. Every post has a globally unique tweet ID. A user's news feed
// contains up to 10 latest tweet IDs from that user and their current followees, newest
// first. Following reveals earlier posts, unfollowing hides them, and a user never follows
// themself. Following is idempotent and unfollowing a missing relationship has no effect.

struct Twitter {}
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
include!("cases/p0355.rs");
