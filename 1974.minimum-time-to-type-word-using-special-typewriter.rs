// @leet start
impl Solution {
    pub fn min_time_to_type(word: String) -> i32 {
        let mut sec = 0;
        let mut curr_idx = b'a';
        for idx in word.bytes() {
            let idx = idx;

            let dist = if idx < curr_idx {
                (curr_idx - idx).min(26 - (curr_idx - idx))
            } else {
                (idx - curr_idx).min(26 - (idx - curr_idx))
            };
            curr_idx = idx;
            sec += dist as i32;
        }
        sec + word.len() as i32
    }
}
// @leet end
