// 157. Read N Characters Given Read4
// Idea: Read four characters per call, copying only the requested prefix of the last block.
// Time: O(min(n, file length) + 1). Space: O(1).

impl Solution {
    pub fn read(reader: &mut Reader, buf: &mut [char], n: usize) -> usize {
        let mut block = [' '; 4];
        let mut written = 0;
        while written < n {
            let count = reader.read4(&mut block);
            let take = count.min(n - written);
            buf[written..written + take].copy_from_slice(&block[..take]);
            written += take;
            if count < 4 {
                break;
            }
        }
        written
    }
}
