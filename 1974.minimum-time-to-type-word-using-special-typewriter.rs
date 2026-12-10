// @leet start
impl Solution {
    pub fn min_time_to_type(word: String) -> i32 {
        let mut sec = 0;
        let mut curr_idx = b'a';
        for idx in word.bytes() {
            let idx = idx;

            let dist = if idx < curr_idx {
                let diff = curr_idx - idx;
                (diff).min(26 - diff)
            } else {
                let diff = idx - curr_idx;
                (diff).min(26 - diff)
            };
            curr_idx = idx;
            sec += dist as i32;
        }
        sec + word.len() as i32
    }
}
// @leet end
