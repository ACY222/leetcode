// @leet start
impl Solution {
    pub fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
        let mut dp = grid;
        let m = dp.len();
        let n = dp[0].len();

        for col in 1..n {
            dp[0][col] += dp[0][col - 1];
        }
        for row in 1..m {
            // the first column
            dp[row][0] += dp[row - 1][0];
            for col in 1..n {
                dp[row][col] += i32::min(dp[row - 1][col], dp[row][col - 1]);
            }
        }

        dp[m - 1][n - 1]
    }
}
// @leet end
