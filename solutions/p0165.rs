// 165. Compare Version Numbers
// Idea: Compare corresponding numeric revisions, reading a missing trailing revision as zero.
// Time: O(m + n). Space: O(1).

impl Solution {
    pub fn compare_version(version1: String, version2: String) -> i32 {
        let mut a = version1.split('.');
        let mut b = version2.split('.');
        loop {
            let (x, y) = (a.next(), b.next());
            if x.is_none() && y.is_none() {
                return 0;
            }
            let x = x.unwrap_or("0").parse::<i32>().unwrap();
            let y = y.unwrap_or("0").parse::<i32>().unwrap();
            match x.cmp(&y) {
                std::cmp::Ordering::Less => return -1,
                std::cmp::Ordering::Greater => return 1,
                std::cmp::Ordering::Equal => continue,
            }
        }
    }
}
