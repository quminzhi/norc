// 351. Android Unlock Patterns
// Idea: Count paths by visited subset and last dot. Check the segment midpoint before adding
// a new dot.
// Time: O(2^d * d^2) for d = 9 dots. Space: O(2^d * d).

impl Solution {
    pub fn number_of_patterns(m: i32, n: i32) -> i32 {
        let mut ways = vec![[0_i32; 9]; 1 << 9];
        for i in 0..9 {
            ways[1 << i][i] = 1;
        }
        let mut count = 0;
        for mask in 1usize..1 << 9 {
            let size = mask.count_ones() as i32;
            if size >= m {
                count += ways[mask].iter().sum::<i32>();
            }
            if size >= n {
                continue;
            }
            for end in 0..9 {
                let paths = ways[mask][end];
                if paths == 0 {
                    continue;
                }
                for next in 0..9 {
                    if mask & (1 << next) != 0 {
                        continue;
                    }
                    let dx = end % 3 + next % 3;
                    let dy = end / 3 + next / 3;
                    if dx % 2 == 0 && dy % 2 == 0 {
                        let middle = (dy / 2) * 3 + dx / 2;
                        if mask & (1 << middle) == 0 {
                            continue;
                        }
                    }
                    ways[mask | (1 << next)][next] += paths;
                }
            }
        }
        count
    }
}
