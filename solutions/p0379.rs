// 379. Design Phone Directory
// Idea: Keep a stack of available numbers and a bitmap to prevent duplicate releases.
// Time: O(n) initialization and O(1) per operation. Space: O(n).

struct PhoneDirectory {
    free: Vec<i32>,
    available: Vec<bool>,
}
impl PhoneDirectory {
    fn new(max_numbers: i32) -> Self {
        Self {
            free: (0..max_numbers).collect(),
            available: vec![true; max_numbers as usize],
        }
    }
    fn get(&mut self) -> i32 {
        let Some(n) = self.free.pop() else { return -1 };
        self.available[n as usize] = false;
        n
    }
    fn check(&self, number: i32) -> bool {
        self.available[number as usize]
    }
    fn release(&mut self, number: i32) {
        if !self.check(number) {
            self.free.push(number);
            self.available[number as usize] = true;
        }
    }
}
