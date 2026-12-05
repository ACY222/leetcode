// @leet start
impl Solution {
    pub fn has_same_digits(s: String) -> bool {
        let n = s.len();
        let mut diff = vec![0; n / 2];
        diff[0] = 1;

        for len in 3..=n {
            // only consider the first half, the second half can be obtained via symmetry
            for i in (1..len / 2).rev() {
                diff[i] = (diff[i] + diff[i - 1]) % 10;
            }
        }

        let nums: Vec<i32> = s.bytes().map(|b| (b - b'0') as i32).collect();
        let mut sum = 0;
        for i in 0..n / 2 {
            sum = (sum + (nums[i] - nums[n - i - 1]) * diff[i]) % 10;
        }
        sum == 0
    }
}
// @leet end
