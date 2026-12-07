// @leet start
impl Solution {
    pub fn max_free_time(event_time: i32, start_time: Vec<i32>, end_time: Vec<i32>) -> i32 {
        let n = start_time.len();

        let gap_len = |idx: usize| -> i32 {
            let prev_end = if idx == 0 { 0 } else { end_time[idx - 1] };
            let next_start = if idx == n { event_time } else { start_time[idx] };
            next_start - prev_end
        };

        let mut top  = [(-1, usize::MAX); 3];

        // index of gap
        for idx in 0..=n {
            let len = gap_len(idx);
            if len > top[0].0 {
                top[2] = top[1];
                top[1] = top[0];
                top[0] = (len, idx);
            } else if len > top[1].0 {
                top[2] = top[1];
                top[1] = (len, idx);
            } else if len > top[2].0 {
                top[2] = (len, idx);
            }
        }

        let mut ans = 0;
        // index of event
        for i in 0..n {
            let event_len = end_time[i] - start_time[i];
            let base_free = gap_len(i) + gap_len(i + 1);

            let mut base_other = 0;
            for &(len, idx) in &top {
                if idx != i && idx != i + 1 {
                    base_other = len;
                    break;
                }
            }

            let candidate = if base_other >= event_len {
                base_free + event_len
            }  else {
                base_free
            };

            ans = ans.max(candidate);
        }

        ans
    }
}
// @leet end
