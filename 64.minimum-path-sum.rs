// @leet start
impl Solution {
    pub fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
        let mut dp = grid;
        let m = dp.len();
        let n = dp[0].len();

        for sum in 1..=(m + n - 2) {
            if sum < n {
                dp[0][sum] += dp[0][sum - 1];
            }
            if sum < m {
                dp[sum][0] += dp[sum - 1][0];
            }
            for i in 1..m.min(sum) {
                let j = sum - i;

                if j < n {
                    dp[i][j] += i32::min(dp[i - 1][j], dp[i][j - 1]);
                }
            }
        }

        dp[m - 1][n - 1]
    }
}
// @leet end
