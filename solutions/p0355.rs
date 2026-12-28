// 355. Design Twitter
// Idea: Keep each author's ten newest posts. Merge the visible timelines with a heap keyed by
// posting time.
// Time: O(1) expected amortized updates, O(f + 10 log(f + 2)) per feed for f followees.
// Space: O(users + links) stored and O(f + 1) per feed.

#[derive(Default)]
struct Twitter {
    clock: usize,
    posts: std::collections::HashMap<i32, std::collections::VecDeque<(usize, i32)>>,
    following: std::collections::HashMap<i32, std::collections::HashSet<i32>>,
}
impl Twitter {
    fn new() -> Self {
        Self::default()
    }
    fn post_tweet(&mut self, user_id: i32, tweet_id: i32) {
        self.clock += 1;
        let timeline = self.posts.entry(user_id).or_default();
        timeline.push_front((self.clock, tweet_id));
        if timeline.len() > 10 {
            timeline.pop_back();
        }
    }
    fn get_news_feed(&self, user_id: i32) -> Vec<i32> {
        let authors = self
            .following
            .get(&user_id)
            .into_iter()
            .flatten()
            .copied()
            .chain(std::iter::once(user_id));
        let initial = authors
            .filter_map(|author| {
                let &(time, _) = self.posts.get(&author)?.front()?;
                Some((time, author, 0usize))
            })
            .collect::<Vec<_>>();
        let mut heap = std::collections::BinaryHeap::from(initial);
        let mut feed = vec![];
        while feed.len() < 10 {
            let Some((_, author, index)) = heap.pop() else {
                break;
            };
            let timeline = &self.posts[&author];
            feed.push(timeline[index].1);
            if let Some(&(time, _)) = timeline.get(index + 1) {
                heap.push((time, author, index + 1));
            }
        }
        feed
    }
    fn follow(&mut self, follower_id: i32, followee_id: i32) {
        self.following
            .entry(follower_id)
            .or_default()
            .insert(followee_id);
    }
    fn unfollow(&mut self, follower_id: i32, followee_id: i32) {
        if let Some(ids) = self.following.get_mut(&follower_id) {
            ids.remove(&followee_id);
        }
    }
}
