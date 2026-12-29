// 362. Design Hit Counter (Medium)
// https://leetcode.com/problems/design-hit-counter/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Record one hit per hit(timestamp) call, counting multiple hits in the same second
// separately. get_hits(t) returns the number of hits in the last 300 seconds, including t but
// excluding t - 300. Calls use positive, nondecreasing timestamps.

struct HitCounter {}
#[allow(unused_variables)]
impl HitCounter {
    fn new() -> Self {
        todo!()
    }
    fn hit(&mut self, timestamp: i32) {
        todo!()
    }
    fn get_hits(&self, timestamp: i32) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0362.rs");
