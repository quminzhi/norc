// 362. Design Hit Counter
// Idea: Reuse one slot for each timestamp modulo 300. Store its actual second to ignore stale
// counts.
// Time: O(1) per hit and O(300) per query. Space: O(300).

struct HitCounter {
    slots: [(i32, i32); 300],
}
impl HitCounter {
    fn new() -> Self {
        Self {
            slots: [(0, 0); 300],
        }
    }
    fn hit(&mut self, timestamp: i32) {
        let bucket = &mut self.slots[timestamp as usize % 300];
        if bucket.0 != timestamp {
            *bucket = (timestamp, 0);
        }
        bucket.1 += 1;
    }
    fn get_hits(&self, timestamp: i32) -> i32 {
        self.slots
            .iter()
            .filter(|(t, _)| timestamp - t < 300)
            .map(|p| p.1)
            .sum()
    }
}
