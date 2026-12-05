// @leet start
impl Solution {
    pub fn has_same_digits(s: String) -> bool {
        let n = s.len();
        let mut diff = vec![0; n];
        diff[0] = 1;
        diff[1] = -1;

        for len in 3..=n {
            for i in (1..len).rev() {
                diff[i] = (diff[i] + diff[i - 1]) % 10;
            }
        }

        let nums: Vec<i32> = s.bytes().map(|b| (b - b'0') as i32).collect();
        nums.iter().zip(&diff).map(|(x, y)| (x * y) % 10).sum::<i32>() % 10 == 0
    }
}
// @leet end
